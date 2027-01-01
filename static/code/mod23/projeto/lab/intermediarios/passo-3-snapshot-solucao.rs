//! Passo 3 do laboratório do Módulo 05: segmentos, snapshot e replay.
//!
//! O snapshot guarda o estado até um LSN e é trocado de forma atômica com
//! `rename`. Segmentos inteiramente cobertos pelo snapshot podem ser
//! descartados; na abertura, só o que tem LSN maior é reproduzido. Rode a
//! partir desta pasta com `rustc --edition 2024 --test passo-3-snapshot-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-2-store-persistente-solucao.rs"]
pub mod base;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use base::Fsync;
use base::wal::{self, ErroWal, Lsn, Registro};

const NOME_SNAPSHOT: &str = "snapshot.bin";
const MAGIC: &[u8; 4] = b"ARMS";
const LIMITE_SEGMENTO: u64 = 256;

#[derive(Debug)]
pub enum ErroSnapshot {
    Io(io::Error),
    Wal(ErroWal),
    Corrupcao(String),
}

impl From<io::Error> for ErroSnapshot {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<ErroWal> for ErroSnapshot {
    fn from(erro: ErroWal) -> Self {
        Self::Wal(erro)
    }
}

pub type Mapa = BTreeMap<Vec<u8>, Vec<u8>>;

fn nome_segmento(id: u64) -> String {
    format!("wal-{id:012}.log")
}

pub fn listar_segmentos(dir: &Path) -> io::Result<Vec<(u64, PathBuf)>> {
    let mut segmentos = Vec::new();
    for entrada in fs::read_dir(dir)? {
        let entrada = entrada?;
        let nome = entrada.file_name().to_string_lossy().into_owned();
        if let Some(numero) = nome
            .strip_prefix("wal-")
            .and_then(|resto| resto.strip_suffix(".log"))
            .and_then(|texto| texto.parse::<u64>().ok())
        {
            segmentos.push((numero, entrada.path()));
        }
    }
    segmentos.sort_by_key(|(id, _)| *id);
    Ok(segmentos)
}

fn sincronizar_diretorio(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

fn codificar_snapshot(lsn: Lsn, mapa: &Mapa) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&lsn.0.to_be_bytes());
    bytes.extend_from_slice(&(mapa.len() as u32).to_be_bytes());
    for (chave, valor) in mapa {
        bytes.extend_from_slice(&(chave.len() as u16).to_be_bytes());
        bytes.extend_from_slice(chave);
        bytes.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        bytes.extend_from_slice(valor);
    }
    let crc = wal::crc32c(&bytes);
    bytes.extend_from_slice(&crc.to_be_bytes());
    bytes
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Option<u16> {
    let fim = pos.checked_add(2)?;
    let fatia = bytes.get(*pos..fim)?;
    *pos = fim;
    Some(u16::from_be_bytes(fatia.try_into().ok()?))
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let fim = pos.checked_add(4)?;
    let fatia = bytes.get(*pos..fim)?;
    *pos = fim;
    Some(u32::from_be_bytes(fatia.try_into().ok()?))
}

pub fn decodificar_snapshot(bytes: &[u8]) -> Result<(Lsn, Mapa), ErroSnapshot> {
    if bytes.len() < 16 || bytes.get(..4) != Some(MAGIC) {
        return Err(ErroSnapshot::Corrupcao("magic invalido".to_owned()));
    }
    let corpo = &bytes[..bytes.len() - 4];
    let crc = u32::from_be_bytes(bytes[bytes.len() - 4..].try_into().unwrap());
    if wal::crc32c(corpo) != crc {
        return Err(ErroSnapshot::Corrupcao("checksum do snapshot".to_owned()));
    }
    let lsn = Lsn(u64::from_be_bytes(corpo[4..12].try_into().unwrap()));
    let mut pos = 12;
    let quantidade = ler_u32(corpo, &mut pos).ok_or_else(|| {
        ErroSnapshot::Corrupcao("snapshot curto".to_owned())
    })?;
    let mut mapa = Mapa::new();
    for _ in 0..quantidade {
        let tamanho_chave = ler_u16(corpo, &mut pos)
            .ok_or_else(|| ErroSnapshot::Corrupcao("snapshot curto".to_owned()))?
            as usize;
        let chave = corpo
            .get(pos..pos + tamanho_chave)
            .ok_or_else(|| ErroSnapshot::Corrupcao("snapshot curto".to_owned()))?
            .to_vec();
        pos += tamanho_chave;
        let tamanho_valor = ler_u32(corpo, &mut pos)
            .ok_or_else(|| ErroSnapshot::Corrupcao("snapshot curto".to_owned()))?
            as usize;
        let valor = corpo
            .get(pos..pos + tamanho_valor)
            .ok_or_else(|| ErroSnapshot::Corrupcao("snapshot curto".to_owned()))?
            .to_vec();
        pos += tamanho_valor;
        mapa.insert(chave, valor);
    }
    if pos != corpo.len() {
        return Err(ErroSnapshot::Corrupcao("bytes sobrando".to_owned()));
    }
    Ok((lsn, mapa))
}

pub struct StoreSnapshot {
    dir: PathBuf,
    fsync: Fsync,
    lsn: Lsn,
    mapa: Mapa,
    ativo: u64,
    arquivo: File,
    tamanho_ativo: u64,
    maior_lsn_segmento: BTreeMap<u64, u64>,
}

impl StoreSnapshot {
    pub fn abrir(dir: impl AsRef<Path>, fsync: Fsync) -> Result<Self, ErroSnapshot> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;
        let caminho_snapshot = dir.join(NOME_SNAPSHOT);
        let (snapshot_lsn, mut mapa) = if caminho_snapshot.exists() {
            decodificar_snapshot(&fs::read(&caminho_snapshot)?)?
        } else {
            (Lsn(0), Mapa::new())
        };

        let segmentos = listar_segmentos(&dir)?;
        let mut maior_id = 0u64;
        let mut lsn = snapshot_lsn;
        let mut maior_lsn_segmento = BTreeMap::new();

        for (indice, (id, caminho)) in segmentos.iter().enumerate() {
            maior_id = maior_id.max(*id);
            let bytes = fs::read(caminho)?;
            let lido = wal::ler_segmento(&bytes)?;
            if lido.cauda_truncada {
                if indice + 1 != segmentos.len() {
                    return Err(ErroSnapshot::Corrupcao(format!(
                        "segmento truncado antes do ultimo: {}",
                        caminho.display()
                    )));
                }
                let arquivo = OpenOptions::new().write(true).open(caminho)?;
                arquivo.set_len(lido.bytes_validos as u64)?;
                arquivo.sync_data()?;
            }
            let mut maior_lsn = 0u64;
            for registro in lido.registros {
                maior_lsn = maior_lsn.max(registro.lsn().0);
                if registro.lsn() <= lsn {
                    continue;
                }
                match registro {
                    Registro::Put { lsn: l, chave, valor } => {
                        mapa.insert(chave, valor);
                        lsn = l;
                    }
                    Registro::Delete { lsn: l, chave } => {
                        mapa.remove(&chave);
                        lsn = l;
                    }
                }
            }
            maior_lsn_segmento.insert(*id, maior_lsn);
        }

        let ativo = maior_id + 1;
        let arquivo = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(nome_segmento(ativo)))?;
        let tamanho_ativo = arquivo.metadata()?.len();
        Ok(Self {
            dir,
            fsync,
            lsn,
            mapa,
            ativo,
            arquivo,
            tamanho_ativo,
            maior_lsn_segmento,
        })
    }

    fn abrir_novo_segmento(&mut self) -> io::Result<()> {
        self.arquivo.sync_data()?;
        self.ativo += 1;
        self.arquivo = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join(nome_segmento(self.ativo)))?;
        self.tamanho_ativo = 0;
        Ok(())
    }

    fn anexar(&mut self, registro: &Registro) -> Result<(), ErroSnapshot> {
        let bytes = wal::codificar(registro);
        if self.tamanho_ativo > 0 && self.tamanho_ativo + bytes.len() as u64 > LIMITE_SEGMENTO {
            self.abrir_novo_segmento()?;
        }
        self.arquivo.write_all(&bytes)?;
        if self.fsync == Fsync::Sempre {
            self.arquivo.sync_data()?;
        }
        self.tamanho_ativo += bytes.len() as u64;
        self.maior_lsn_segmento.insert(self.ativo, registro.lsn().0);
        Ok(())
    }

    pub fn inserir(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), ErroSnapshot> {
        let lsn = Lsn(self.lsn.0 + 1);
        let registro = Registro::Put {
            lsn,
            chave: chave.to_vec(),
            valor: valor.to_vec(),
        };
        self.anexar(&registro)?;
        self.lsn = lsn;
        self.mapa.insert(chave.to_vec(), valor.to_vec());
        Ok(())
    }

    pub fn remover(&mut self, chave: &[u8]) -> Result<bool, ErroSnapshot> {
        if !self.mapa.contains_key(chave) {
            return Ok(false);
        }
        let lsn = Lsn(self.lsn.0 + 1);
        let registro = Registro::Delete {
            lsn,
            chave: chave.to_vec(),
        };
        self.anexar(&registro)?;
        self.lsn = lsn;
        self.mapa.remove(chave);
        Ok(true)
    }

    pub fn obter(&self, chave: &[u8]) -> Option<&[u8]> {
        self.mapa.get(chave).map(Vec::as_slice)
    }

    pub fn ultimo_lsn(&self) -> Lsn {
        self.lsn
    }

    /// Grava o snapshot, rotaciona o segmento e apaga os segmentos cobertos.
    pub fn tirar_snapshot(&mut self) -> Result<Lsn, ErroSnapshot> {
        self.arquivo.sync_data()?;
        let lsn = self.lsn;
        let bytes = codificar_snapshot(lsn, &self.mapa);
        let temporario = self.dir.join("snapshot.bin.tmp");
        let destino = self.dir.join(NOME_SNAPSHOT);
        {
            let mut arquivo = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&temporario)?;
            arquivo.write_all(&bytes)?;
            arquivo.sync_all()?;
        }
        fs::rename(&temporario, &destino)?;
        sincronizar_diretorio(&self.dir)?;
        self.abrir_novo_segmento()?;

        let cobertos: Vec<u64> = self
            .maior_lsn_segmento
            .iter()
            .filter_map(|(id, maior)| (*maior <= lsn.0).then_some(*id))
            .filter(|id| *id != self.ativo)
            .collect();
        for id in cobertos {
            fs::remove_file(self.dir.join(nome_segmento(id)))?;
            self.maior_lsn_segmento.remove(&id);
        }
        Ok(lsn)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    fn dir_temporario(nome: &str) -> PathBuf {
        let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "armazem-lab3-{}-{id}-{nome}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn snapshot_rotaciona_e_sobrevive_ao_reinicio() {
        let dir = dir_temporario("snapshot");
        {
            let mut store = StoreSnapshot::abrir(&dir, Fsync::Sempre).unwrap();
            for i in 0..30 {
                store
                    .inserir(format!("sku-{i}").as_bytes(), b"valor")
                    .unwrap();
            }
            let antes = listar_segmentos(&dir).unwrap().len();
            assert!(antes >= 2, "deveria ter rotacionado: {antes}");
            let lsn = store.tirar_snapshot().unwrap();
            assert_eq!(lsn, Lsn(30));
            assert_eq!(listar_segmentos(&dir).unwrap().len(), 1);
            store.inserir(b"sku-30", b"depois").unwrap();
        }
        let store = StoreSnapshot::abrir(&dir, Fsync::Sempre).unwrap();
        assert_eq!(store.obter(b"sku-0"), Some(&b"valor"[..]));
        assert_eq!(store.obter(b"sku-29"), Some(&b"valor"[..]));
        assert_eq!(store.obter(b"sku-30"), Some(&b"depois"[..]));
        assert_eq!(store.ultimo_lsn(), Lsn(31));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_corrompido_e_rejeitado() {
        let dir = dir_temporario("corrompido");
        {
            let mut store = StoreSnapshot::abrir(&dir, Fsync::Nunca).unwrap();
            store.inserir(b"a", b"1").unwrap();
            store.tirar_snapshot().unwrap();
        }
        let caminho = dir.join(NOME_SNAPSHOT);
        let mut bytes = fs::read(&caminho).unwrap();
        bytes[5] ^= 0x01;
        fs::write(&caminho, bytes).unwrap();
        let erro = StoreSnapshot::abrir(&dir, Fsync::Nunca).err().expect("erro");
        assert!(matches!(erro, ErroSnapshot::Corrupcao(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cauda_truncada_no_ultimo_segmento_e_descartada() {
        let dir = dir_temporario("truncada");
        {
            let mut store = StoreSnapshot::abrir(&dir, Fsync::Sempre).unwrap();
            store.inserir(b"a", b"1").unwrap();
            store.inserir(b"b", b"2").unwrap();
        }
        let segmentos = listar_segmentos(&dir).unwrap();
        let caminho = segmentos.last().unwrap().1.clone();
        let mut bytes = fs::read(&caminho).unwrap();
        bytes.truncate(bytes.len() - 2);
        fs::write(&caminho, bytes).unwrap();

        let store = StoreSnapshot::abrir(&dir, Fsync::Sempre).unwrap();
        assert_eq!(store.obter(b"a"), Some(&b"1"[..]));
        assert_eq!(store.obter(b"b"), None);
        assert_eq!(store.ultimo_lsn(), Lsn(1));
        let _ = fs::remove_dir_all(&dir);
    }
}
