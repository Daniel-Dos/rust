//! Passo 2 do laboratório do Módulo 05: store persistente sobre o WAL.
//!
//! Toda escrita grava o registro no arquivo antes de alterar o mapa em
//! memória. Ao abrir, o arquivo é lido e reproduzido; truncamento só é aceito
//! na cauda. Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-2-store-persistente-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-1-wal-formato-solucao.rs"]
pub mod wal;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use wal::{ErroWal, Lsn, Registro};

const ARQUIVO_WAL: &str = "wal.log";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fsync {
    Sempre,
    Nunca,
}

#[derive(Debug)]
pub enum ErroStore {
    Io(io::Error),
    Wal(ErroWal),
}

impl From<io::Error> for ErroStore {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<ErroWal> for ErroStore {
    fn from(erro: ErroWal) -> Self {
        Self::Wal(erro)
    }
}

pub struct StorePersistente {
    dir: PathBuf,
    arquivo: File,
    fsync: Fsync,
    lsn: u64,
    mapa: BTreeMap<String, Vec<u8>>,
}

impl StorePersistente {
    pub fn abrir(dir: impl AsRef<Path>, fsync: Fsync) -> Result<Self, ErroStore> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;
        let caminho = dir.join(ARQUIVO_WAL);
        let mut mapa = BTreeMap::new();
        let mut lsn = 0u64;

        if caminho.exists() {
            let bytes = fs::read(&caminho)?;
            let lido = wal::ler_segmento(&bytes)?;
            if lido.cauda_truncada {
                let arquivo = OpenOptions::new().write(true).open(&caminho)?;
                arquivo.set_len(lido.bytes_validos as u64)?;
                arquivo.sync_data()?;
            }
            for registro in lido.registros {
                lsn = lsn.max(registro.lsn().0);
                match registro {
                    Registro::Put { chave, valor, .. } => {
                        mapa.insert(String::from_utf8_lossy(&chave).into_owned(), valor);
                    }
                    Registro::Delete { chave, .. } => {
                        mapa.remove(String::from_utf8_lossy(&chave).as_ref());
                    }
                }
            }
        }

        let arquivo = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&caminho)?;
        Ok(Self {
            dir,
            arquivo,
            fsync,
            lsn,
            mapa,
        })
    }

    fn anexar(&mut self, registro: &Registro) -> Result<(), ErroStore> {
        let bytes = wal::codificar(registro);
        self.arquivo.write_all(&bytes)?;
        if self.fsync == Fsync::Sempre {
            self.arquivo.sync_data()?;
        }
        Ok(())
    }

    pub fn inserir(&mut self, chave: &str, valor: &[u8]) -> Result<(), ErroStore> {
        self.lsn += 1;
        let registro = Registro::Put {
            lsn: Lsn(self.lsn),
            chave: chave.as_bytes().to_vec(),
            valor: valor.to_vec(),
        };
        self.anexar(&registro)?;
        self.mapa.insert(chave.to_owned(), valor.to_vec());
        Ok(())
    }

    pub fn remover(&mut self, chave: &str) -> Result<bool, ErroStore> {
        if !self.mapa.contains_key(chave) {
            return Ok(false);
        }
        self.lsn += 1;
        let registro = Registro::Delete {
            lsn: Lsn(self.lsn),
            chave: chave.as_bytes().to_vec(),
        };
        self.anexar(&registro)?;
        self.mapa.remove(chave);
        Ok(true)
    }

    pub fn obter(&self, chave: &str) -> Option<&[u8]> {
        self.mapa.get(chave).map(Vec::as_slice)
    }

    pub fn listar(&self) -> Vec<&str> {
        self.mapa.keys().map(String::as_str).collect()
    }

    pub fn ultimo_lsn(&self) -> u64 {
        self.lsn
    }

    pub fn caminho_wal(&self) -> PathBuf {
        self.dir.join(ARQUIVO_WAL)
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
            "armazem-lab2-{}-{id}-{nome}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn reabre_e_reconstroi_o_estado() {
        let dir = dir_temporario("reabre");
        {
            let mut store = StorePersistente::abrir(&dir, Fsync::Sempre).unwrap();
            store.inserir("sku-1", b"abc").unwrap();
            store.inserir("sku-2", b"def").unwrap();
            assert!(store.remover("sku-1").unwrap());
            assert!(!store.remover("sku-1").unwrap());
        }
        let store = StorePersistente::abrir(&dir, Fsync::Sempre).unwrap();
        assert_eq!(store.obter("sku-1"), None);
        assert_eq!(store.obter("sku-2"), Some(&b"def"[..]));
        assert_eq!(store.ultimo_lsn(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncamento_na_cauda_descarta_ultimo_registro() {
        let dir = dir_temporario("truncada");
        {
            let mut store = StorePersistente::abrir(&dir, Fsync::Sempre).unwrap();
            store.inserir("sku-1", b"abc").unwrap();
            store.inserir("sku-2", b"def").unwrap();
        }
        let caminho = dir.join(ARQUIVO_WAL);
        let mut bytes = fs::read(&caminho).unwrap();
        bytes.truncate(bytes.len() - 4);
        fs::write(&caminho, bytes).unwrap();

        let mut store = StorePersistente::abrir(&dir, Fsync::Sempre).unwrap();
        assert_eq!(store.obter("sku-1"), Some(&b"abc"[..]));
        assert_eq!(store.obter("sku-2"), None);
        assert_eq!(store.ultimo_lsn(), 1);
        store.inserir("sku-3", b"ghi").unwrap();
        let reaberto = StorePersistente::abrir(&dir, Fsync::Sempre).unwrap();
        assert_eq!(reaberto.obter("sku-3"), Some(&b"ghi"[..]));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupcao_no_meio_falha_ao_abrir() {
        let dir = dir_temporario("corrupcao");
        {
            let mut store = StorePersistente::abrir(&dir, Fsync::Nunca).unwrap();
            store.inserir("sku-1", b"abc").unwrap();
            store.inserir("sku-2", b"def").unwrap();
        }
        let caminho = dir.join(ARQUIVO_WAL);
        let mut bytes = fs::read(&caminho).unwrap();
        bytes[25] ^= 0x01;
        fs::write(&caminho, bytes).unwrap();

        let erro = StorePersistente::abrir(&dir, Fsync::Nunca)
            .err()
            .expect("corrupção");
        assert!(matches!(
            erro,
            ErroStore::Wal(ErroWal::Corrupcao { offset: 0, .. })
        ));
        let _ = fs::remove_dir_all(&dir);
    }
}
