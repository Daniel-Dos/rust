//! Camada persistente do `armazem`: WAL, snapshot atômico, replay idempotente e
//! rotação de segmentos.
//!
//! Toda escrita vai primeiro para o segmento do WAL. Só depois de o arquivo
//! receber o registro (e o `fsync`, conforme a política) a operação é aplicada
//! ao armazém em memória e confirmada para quem chamou. Ao abrir o diretório,
//! o snapshot é carregado e os segmentos são reproduzidos em ordem de LSN,
//! ignorando registros já cobertos.

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use armazem_core::{
    Armazem, Chave, ErroArmazem, ErroChave, ErroValor, Metricas, MetricasSnapshot, Resultado, Valor,
};
use armazem_ffi::{self as ffi};
use armazem_mmap::{ArquivoMapeado, SegmentoMapeado};
use armazem_store::ArmazemSharded;
use armazem_wal::{ErroWal, Lsn, Registro, codificar, ler_segmento};

const MAGIC_SNAPSHOT: &[u8; 4] = b"ARMS";
const MAGIC_SNAPSHOT_COMPRIMIDO: &[u8; 4] = b"ARMZ";
const NOME_SNAPSHOT: &str = "snapshot.bin";
const SEGMENTO_MAX_BYTES: u64 = 64 * 1024;
const ESCRITAS_POR_LOTE: usize = 64;

/// Quantos bytes de snapshot são o último campo (o checksum).
const TAM_CRC_SNAPSHOT: usize = 4;

/// Implementação usada para ler e validar segmentos do WAL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PerfilWal {
    /// Implementação de referência de `armazem-wal`.
    #[default]
    Baseline,
    /// Leitura zero-copy e CRC32C otimizado de `armazem-fast`.
    Rapido,
}

impl PerfilWal {
    #[must_use]
    pub fn parse(texto: &str) -> Option<Self> {
        match texto {
            "baseline" => Some(Self::Baseline),
            "rapido" => Some(Self::Rapido),
            _ => None,
        }
    }

    #[must_use]
    pub const fn nome(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Rapido => "rapido",
        }
    }
}

fn ler_segmento_por_perfil(
    bytes: &[u8],
    perfil: PerfilWal,
) -> Result<(Vec<Registro>, usize, bool), ErroWal> {
    match perfil {
        PerfilWal::Baseline => {
            let lido = ler_segmento(bytes)?;
            Ok((lido.registros, lido.bytes_validos, lido.cauda_truncada))
        }
        PerfilWal::Rapido => {
            let lido = armazem_fast::ler_segmento_ref(bytes)?;
            let registros = lido
                .registros
                .iter()
                .copied()
                .map(armazem_fast::para_registro)
                .collect();
            Ok((registros, lido.bytes_validos, lido.cauda_truncada))
        }
    }
}

/// Política de `fsync` aplicada a cada registro de WAL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fsync {
    /// Sincroniza os dados do arquivo depois de cada registro.
    Sempre,
    /// Sincroniza a cada [`ESCRITAS_POR_LOTE`] registros ou em `sincronizar`.
    Lote,
    /// Nunca chama `fsync`; útil apenas para testes e dados descartáveis.
    Nunca,
}

impl Fsync {
    #[must_use]
    pub fn parse(texto: &str) -> Option<Self> {
        match texto {
            "sempre" => Some(Self::Sempre),
            "lote" => Some(Self::Lote),
            "nunca" => Some(Self::Nunca),
            _ => None,
        }
    }

    #[must_use]
    pub const fn nome(self) -> &'static str {
        match self {
            Self::Sempre => "sempre",
            Self::Lote => "lote",
            Self::Nunca => "nunca",
        }
    }
}

/// Erros da camada persistente.
#[derive(Debug)]
pub enum ErroPersist {
    Io(String),
    Wal(ErroWal),
    Armazem(ErroArmazem),
    Corrupcao(String),
    Ffi(String),
}

impl fmt::Display for ErroPersist {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(detalhe) => write!(formatter, "erro de I/O: {detalhe}"),
            Self::Wal(erro) => write!(formatter, "erro no WAL: {erro}"),
            Self::Armazem(erro) => write!(formatter, "erro do armazém: {erro}"),
            Self::Corrupcao(detalhe) => write!(formatter, "corrupção detectada: {detalhe}"),
            Self::Ffi(detalhe) => write!(formatter, "erro na biblioteca nativa: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroPersist {}

impl From<io::Error> for ErroPersist {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro.to_string())
    }
}

impl From<ErroWal> for ErroPersist {
    fn from(erro: ErroWal) -> Self {
        Self::Wal(erro)
    }
}

impl From<ErroArmazem> for ErroPersist {
    fn from(erro: ErroArmazem) -> Self {
        Self::Armazem(erro)
    }
}

impl From<ErroChave> for ErroPersist {
    fn from(erro: ErroChave) -> Self {
        Self::Armazem(ErroArmazem::Chave(erro))
    }
}

impl From<ErroValor> for ErroPersist {
    fn from(erro: ErroValor) -> Self {
        Self::Armazem(ErroArmazem::Valor(erro))
    }
}

/// Resultado de uma verificação do diretório de dados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relatorio {
    pub ultimo_lsn: Lsn,
    pub registros: usize,
    pub segmentos: usize,
    pub tem_snapshot: bool,
    pub cauda_truncada: bool,
}

type Mapa = BTreeMap<Vec<u8>, Vec<u8>>;

fn nome_segmento(id: u64) -> String {
    format!("wal-{id:012}.log")
}

fn id_segmento(nome: &str) -> Option<u64> {
    let resto = nome.strip_prefix("wal-")?.strip_suffix(".log")?;
    resto.parse().ok()
}

fn segmentos_do_diretorio(dir: &Path) -> io::Result<Vec<(u64, PathBuf)>> {
    let mut segmentos = Vec::new();
    for entrada in fs::read_dir(dir)? {
        let entrada = entrada?;
        if let Some(nome) = entrada.file_name().to_str()
            && let Some(id) = id_segmento(nome)
        {
            segmentos.push((id, entrada.path()));
        }
    }
    segmentos.sort_by_key(|(id, _)| *id);
    Ok(segmentos)
}

fn sincronizar_diretorio(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

/// Corpo do snapshot no formato v1: `ARMS`, LSN, quantidade e entradas.
/// O checksum fica fora deste corpo, no fim do arquivo.
fn corpo_snapshot_v1(ultimo_lsn: Lsn, mapa: &Mapa) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC_SNAPSHOT);
    bytes.extend_from_slice(&ultimo_lsn.get().to_be_bytes());
    bytes.extend_from_slice(&(mapa.len() as u32).to_be_bytes());
    for (chave, valor) in mapa {
        bytes.extend_from_slice(&(chave.len() as u16).to_be_bytes());
        bytes.extend_from_slice(chave);
        bytes.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        bytes.extend_from_slice(valor);
    }
    bytes
}

/// Codifica o snapshot: tenta comprimir o corpo com a biblioteca nativa e só
/// usa o formato `ARMZ` quando o resultado fica menor que o `ARMS` original.
/// O checksum é calculado pela mesma biblioteca C (`armazem_crc32c`).
fn codificar_snapshot(ultimo_lsn: Lsn, mapa: &Mapa) -> Result<Vec<u8>, ErroPersist> {
    let corpo = corpo_snapshot_v1(ultimo_lsn, mapa);
    let comprimido = ffi::comprimir(&corpo).map_err(|erro| ErroPersist::Ffi(erro.to_string()))?;

    let mut bytes = if comprimido.len() + 12 < corpo.len() {
        let mut bytes = Vec::with_capacity(16 + comprimido.len());
        bytes.extend_from_slice(MAGIC_SNAPSHOT_COMPRIMIDO);
        bytes.extend_from_slice(&(corpo.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&(comprimido.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&comprimido);
        bytes
    } else {
        corpo
    };
    let crc = ffi::crc32c(&bytes);
    bytes.extend_from_slice(&crc.to_be_bytes());
    Ok(bytes)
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

fn decodificar_corpo_v1(corpo: &[u8]) -> Result<(Lsn, Mapa), ErroPersist> {
    if corpo.len() < 16 || corpo.get(..4) != Some(MAGIC_SNAPSHOT) {
        return Err(ErroPersist::Corrupcao(
            "snapshot com magic inválido ou curto demais".to_owned(),
        ));
    }
    let mut pos = 4;
    let ultimo_lsn = u64::from_be_bytes(
        corpo
            .get(pos..pos + 8)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?
            .try_into()
            .expect("8 bytes"),
    );
    pos += 8;
    let quantidade = ler_u32(corpo, &mut pos)
        .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?;
    let mut mapa = Mapa::new();
    for _ in 0..quantidade {
        let tamanho_chave = ler_u16(corpo, &mut pos)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?
            as usize;
        let fim_chave = pos
            .checked_add(tamanho_chave)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot inválido".to_owned()))?;
        let chave = corpo
            .get(pos..fim_chave)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?
            .to_vec();
        pos = fim_chave;
        let tamanho_valor = ler_u32(corpo, &mut pos)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?
            as usize;
        let fim_valor = pos
            .checked_add(tamanho_valor)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot inválido".to_owned()))?;
        let valor = corpo
            .get(pos..fim_valor)
            .ok_or_else(|| ErroPersist::Corrupcao("snapshot curto".to_owned()))?
            .to_vec();
        pos = fim_valor;
        mapa.insert(chave, valor);
    }
    if pos != corpo.len() {
        return Err(ErroPersist::Corrupcao(
            "bytes sobrando no snapshot".to_owned(),
        ));
    }
    Ok((Lsn::novo(ultimo_lsn), mapa))
}

fn decodificar_snapshot(bytes: &[u8]) -> Result<(Lsn, Mapa), ErroPersist> {
    if bytes.len() < 8 || bytes.len() <= TAM_CRC_SNAPSHOT {
        return Err(ErroPersist::Corrupcao(
            "snapshot com magic inválido ou curto demais".to_owned(),
        ));
    }
    let corpo = &bytes[..bytes.len() - TAM_CRC_SNAPSHOT];
    let crc_gravado = u32::from_be_bytes(
        bytes[bytes.len() - TAM_CRC_SNAPSHOT..]
            .try_into()
            .expect("4 bytes"),
    );
    if ffi::crc32c(corpo) != crc_gravado {
        return Err(ErroPersist::Corrupcao(
            "checksum do snapshot não confere".to_owned(),
        ));
    }
    let magic = bytes.get(..4);
    if magic == Some(MAGIC_SNAPSHOT.as_slice()) {
        decodificar_corpo_v1(corpo)
    } else if magic == Some(MAGIC_SNAPSHOT_COMPRIMIDO.as_slice()) {
        if corpo.len() < 12 {
            return Err(ErroPersist::Corrupcao(
                "snapshot comprimido curto demais".to_owned(),
            ));
        }
        let tamanho_original =
            u32::from_be_bytes(corpo[4..8].try_into().expect("4 bytes")) as usize;
        let tamanho_comprimido =
            u32::from_be_bytes(corpo[8..12].try_into().expect("4 bytes")) as usize;
        let comprimido = &corpo[12..];
        if comprimido.len() != tamanho_comprimido {
            return Err(ErroPersist::Corrupcao(
                "tamanho comprimido do snapshot não confere".to_owned(),
            ));
        }
        let bruto = ffi::descomprimir(comprimido, tamanho_original).map_err(|erro| {
            ErroPersist::Corrupcao(format!("snapshot comprimido inválido: {erro}"))
        })?;
        decodificar_corpo_v1(&bruto)
    } else {
        Err(ErroPersist::Corrupcao(
            "snapshot com magic inválido ou curto demais".to_owned(),
        ))
    }
}

struct Estado {
    store: ArmazemSharded,
    dir: PathBuf,
    fsync: Fsync,
    ultimo_lsn: Lsn,
    segmento_ativo: u64,
    arquivo: File,
    tamanho_ativo: u64,
    escritas_sem_sync: usize,
    maior_lsn_segmento: BTreeMap<u64, u64>,
}

impl Estado {
    fn abrir_segmento(dir: &Path, id: u64) -> io::Result<(File, u64)> {
        let caminho = dir.join(nome_segmento(id));
        let arquivo = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(&caminho)?;
        let tamanho = arquivo.metadata()?.len();
        Ok((arquivo, tamanho))
    }

    fn anexar(&mut self, registro: &Registro) -> io::Result<()> {
        let bytes = codificar(registro);
        if self.tamanho_ativo > 0 && self.tamanho_ativo + bytes.len() as u64 > SEGMENTO_MAX_BYTES {
            self.arquivo.sync_data()?;
            self.segmento_ativo += 1;
            let (arquivo, tamanho) = Self::abrir_segmento(&self.dir, self.segmento_ativo)?;
            self.arquivo = arquivo;
            self.tamanho_ativo = tamanho;
        }
        self.arquivo.write_all(&bytes)?;
        self.tamanho_ativo += bytes.len() as u64;
        self.maior_lsn_segmento
            .insert(self.segmento_ativo, registro.lsn().get());
        self.escritas_sem_sync += 1;
        let sincronizar = match self.fsync {
            Fsync::Sempre => true,
            Fsync::Lote => self.escritas_sem_sync >= ESCRITAS_POR_LOTE,
            Fsync::Nunca => false,
        };
        if sincronizar {
            self.arquivo.sync_data()?;
            self.escritas_sem_sync = 0;
        }
        Ok(())
    }

    fn rotacionar(&mut self) -> io::Result<()> {
        self.arquivo.sync_data()?;
        self.segmento_ativo += 1;
        let (arquivo, tamanho) = Self::abrir_segmento(&self.dir, self.segmento_ativo)?;
        self.arquivo = arquivo;
        self.tamanho_ativo = tamanho;
        self.escritas_sem_sync = 0;
        Ok(())
    }

    fn descartar_segmentos_cobertos(&mut self, ultimo_lsn: Lsn) -> io::Result<()> {
        let cobertos: Vec<u64> = self
            .maior_lsn_segmento
            .iter()
            .filter_map(|(id, maior)| (*maior <= ultimo_lsn.get()).then_some(*id))
            .filter(|id| *id != self.segmento_ativo)
            .collect();
        for id in cobertos {
            fs::remove_file(self.dir.join(nome_segmento(id)))?;
            self.maior_lsn_segmento.remove(&id);
        }
        Ok(())
    }

    fn aplicar(&self, mapa: &mut Mapa, registro: &Registro) {
        match registro {
            Registro::Put { chave, valor, .. } => {
                mapa.insert(chave.clone(), valor.clone());
            }
            Registro::Delete { chave, .. } => {
                mapa.remove(chave);
            }
        }
    }
}

/// Armazém persistente apoiado em WAL e snapshots.
#[derive(Clone)]
pub struct Persistente {
    estado: Arc<Mutex<Estado>>,
    metricas: Metricas,
}

impl Persistente {
    /// Abre (ou cria) o diretório de dados e recupera o estado.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção no snapshot ou no WAL, ou LSN fora de
    /// ordem.
    pub fn abrir(dir: impl AsRef<Path>, shards: usize, fsync: Fsync) -> Result<Self, ErroPersist> {
        Self::abrir_com_perfil(dir, shards, fsync, PerfilWal::Baseline)
    }

    /// Como [`Persistente::abrir`], escolhendo o perfil de leitura do WAL.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção no snapshot ou no WAL, ou LSN fora de
    /// ordem.
    pub fn abrir_com_perfil(
        dir: impl AsRef<Path>,
        shards: usize,
        fsync: Fsync,
        perfil: PerfilWal,
    ) -> Result<Self, ErroPersist> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;
        let store = ArmazemSharded::novo(shards)?;

        let caminho_snapshot = dir.join(NOME_SNAPSHOT);
        let (snapshot_lsn, mapa_snapshot) = if caminho_snapshot.exists() {
            let bytes = fs::read(&caminho_snapshot)?;
            decodificar_snapshot(&bytes)?
        } else {
            (Lsn::novo(0), Mapa::new())
        };
        for (chave, valor) in mapa_snapshot {
            let chave = Chave::nova(String::from_utf8(chave).map_err(|_| {
                ErroPersist::Corrupcao("chave do snapshot não é UTF-8".to_owned())
            })?)?;
            let valor = Valor::novo(valor)?;
            store.inserir(chave, valor)?;
        }

        let segmentos = segmentos_do_diretorio(&dir)?;
        let mut maior_id = 0u64;
        let mut ultimo_lsn = snapshot_lsn;
        let mut maior_lsn_segmento = BTreeMap::new();

        for (indice, (id, caminho)) in segmentos.iter().enumerate() {
            maior_id = maior_id.max(*id);
            let bytes = fs::read(caminho)?;
            let ultimo = indice + 1 == segmentos.len();
            let (registros, bytes_validos, cauda_truncada) =
                ler_segmento_por_perfil(&bytes, perfil)?;
            if cauda_truncada {
                if !ultimo {
                    return Err(ErroPersist::Corrupcao(format!(
                        "segmento {} truncado antes do último",
                        caminho.display()
                    )));
                }
                let arquivo = OpenOptions::new().write(true).open(caminho)?;
                arquivo.set_len(bytes_validos as u64)?;
                arquivo.sync_data()?;
            }
            let mut maior_lsn = 0u64;
            for registro in registros {
                maior_lsn = maior_lsn.max(registro.lsn().get());
                if registro.lsn() <= ultimo_lsn {
                    continue;
                }
                match registro {
                    Registro::Put { lsn, chave, valor } => {
                        let chave = Chave::nova(String::from_utf8(chave).map_err(|_| {
                            ErroPersist::Corrupcao("chave não é UTF-8 válido".to_owned())
                        })?)?;
                        let valor = Valor::novo(valor)?;
                        store.inserir(chave, valor)?;
                        ultimo_lsn = lsn;
                    }
                    Registro::Delete { lsn, chave } => {
                        let chave = Chave::nova(String::from_utf8(chave).map_err(|_| {
                            ErroPersist::Corrupcao("chave não é UTF-8 válido".to_owned())
                        })?)?;
                        let _ = store.remover(&chave);
                        ultimo_lsn = lsn;
                    }
                }
            }
            maior_lsn_segmento.insert(*id, maior_lsn);
        }

        let metricas = store.metricas();
        let segmento_ativo = maior_id + 1;
        let (arquivo, tamanho_ativo) = Estado::abrir_segmento(&dir, segmento_ativo)?;
        let estado = Estado {
            store,
            dir,
            fsync,
            ultimo_lsn,
            segmento_ativo,
            arquivo,
            tamanho_ativo,
            escritas_sem_sync: 0,
            maior_lsn_segmento,
        };
        Ok(Self {
            estado: Arc::new(Mutex::new(estado)),
            metricas,
        })
    }

    #[must_use]
    pub fn metricas(&self) -> Metricas {
        self.metricas.clone()
    }

    #[must_use]
    pub fn metricas_snapshot(&self) -> MetricasSnapshot {
        self.metricas.snapshot()
    }

    #[must_use]
    pub fn ultimo_lsn(&self) -> Lsn {
        self.bloquear().ultimo_lsn
    }

    fn bloquear(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().expect("mutex do WAL sem envenenamento")
    }

    /// Força o `fsync` do segmento ativo.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O.
    pub fn sincronizar(&self) -> Result<(), ErroPersist> {
        let mut estado = self.bloquear();
        estado.arquivo.sync_data()?;
        estado.escritas_sem_sync = 0;
        Ok(())
    }

    /// Grava um snapshot atômico, abre um segmento novo e descarta segmentos
    /// totalmente cobertos pelo snapshot.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O ou do WAL ao sincronizar.
    pub fn tirar_snapshot(&self) -> Result<Lsn, ErroPersist> {
        let mut estado = self.bloquear();
        estado.arquivo.sync_data()?;
        let lsn = estado.ultimo_lsn;
        let mut mapa = Mapa::new();
        for (chave, valor) in estado.store.exportar() {
            mapa.insert(chave.into_bytes(), valor);
        }
        let bytes = codificar_snapshot(lsn, &mapa)?;
        let temporario = estado.dir.join("snapshot.bin.tmp");
        let destino = estado.dir.join(NOME_SNAPSHOT);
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
        sincronizar_diretorio(&estado.dir)?;
        estado.rotacionar()?;
        estado.descartar_segmentos_cobertos(lsn)?;
        Ok(lsn)
    }

    /// Verifica snapshot e segmentos sem abrir o armazém para escrita.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção ou LSN fora de ordem.
    pub fn verificar(dir: impl AsRef<Path>) -> Result<Relatorio, ErroPersist> {
        Self::verificar_com_perfil(dir, PerfilWal::Baseline)
    }

    /// Como [`Persistente::verificar`], escolhendo o perfil de leitura do WAL.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção ou LSN fora de ordem.
    pub fn verificar_com_perfil(
        dir: impl AsRef<Path>,
        perfil: PerfilWal,
    ) -> Result<Relatorio, ErroPersist> {
        let dir = dir.as_ref();
        let mut ultimo_lsn = Lsn::novo(0);
        let mut tem_snapshot = false;
        let caminho_snapshot = dir.join(NOME_SNAPSHOT);
        if caminho_snapshot.exists() {
            let bytes = fs::read(&caminho_snapshot)?;
            let (lsn, _) = decodificar_snapshot(&bytes)?;
            ultimo_lsn = lsn;
            tem_snapshot = true;
        }
        let segmentos = segmentos_do_diretorio(dir)?;
        let mut registros = 0usize;
        let mut cauda_truncada = false;
        for (indice, (_, caminho)) in segmentos.iter().enumerate() {
            let bytes = fs::read(caminho)?;
            let (lidos, _, truncado) = ler_segmento_por_perfil(&bytes, perfil)?;
            let ultimo = indice + 1 == segmentos.len();
            if truncado {
                if !ultimo {
                    return Err(ErroPersist::Corrupcao(format!(
                        "segmento {} truncado antes do último",
                        caminho.display()
                    )));
                }
                cauda_truncada = true;
            }
            for registro in lidos {
                registros += 1;
                if registro.lsn() > ultimo_lsn {
                    ultimo_lsn = registro.lsn();
                }
            }
        }
        Ok(Relatorio {
            ultimo_lsn,
            registros,
            segmentos: segmentos.len(),
            tem_snapshot,
            cauda_truncada,
        })
    }

    /// Como [`Persistente::verificar`], mas lê snapshot e segmentos por
    /// `mmap` somente leitura em vez de `fs::read`.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção no snapshot ou no WAL, ou segmento
    /// truncado antes do último.
    pub fn verificar_com_mmap(dir: impl AsRef<Path>) -> Result<Relatorio, ErroPersist> {
        Self::verificar_com_mmap_com_perfil(dir, PerfilWal::Baseline)
    }

    /// Como [`Persistente::verificar_com_mmap`], escolhendo o perfil de leitura
    /// do WAL. O snapshot e os segmentos continuam sendo lidos por `mmap`.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O, corrupção no snapshot ou no WAL, ou segmento
    /// truncado antes do último.
    pub fn verificar_com_mmap_com_perfil(
        dir: impl AsRef<Path>,
        perfil: PerfilWal,
    ) -> Result<Relatorio, ErroPersist> {
        let dir = dir.as_ref();
        let mut ultimo_lsn = Lsn::novo(0);
        let mut tem_snapshot = false;
        let caminho_snapshot = dir.join(NOME_SNAPSHOT);
        if caminho_snapshot.exists() {
            let mapeado = ArquivoMapeado::abrir(&caminho_snapshot).map_err(erro_mapa)?;
            let (lsn, _) = decodificar_snapshot(mapeado.bytes())?;
            ultimo_lsn = lsn;
            tem_snapshot = true;
        }
        let segmentos = segmentos_do_diretorio(dir)?;
        let mut registros = 0usize;
        let mut cauda_truncada = false;
        for (indice, (_, caminho)) in segmentos.iter().enumerate() {
            let segmento = SegmentoMapeado::abrir(caminho).map_err(erro_mapa)?;
            let ultimo = indice + 1 == segmentos.len();
            let (lidos, _, truncado) = ler_segmento_por_perfil(segmento.bytes(), perfil)?;
            if truncado {
                if !ultimo {
                    return Err(ErroPersist::Corrupcao(format!(
                        "segmento {} truncado antes do último",
                        caminho.display()
                    )));
                }
                cauda_truncada = true;
            }
            for registro in lidos {
                registros += 1;
                if registro.lsn() > ultimo_lsn {
                    ultimo_lsn = registro.lsn();
                }
            }
        }
        Ok(Relatorio {
            ultimo_lsn,
            registros,
            segmentos: segmentos.len(),
            tem_snapshot,
            cauda_truncada,
        })
    }

    fn falha_interna(erro: impl fmt::Display) -> ErroArmazem {
        ErroArmazem::FalhaInterna(erro.to_string())
    }
}

impl Armazem for Persistente {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        let mut estado = self.bloquear();
        let lsn = estado.ultimo_lsn.proximo();
        let registro = Registro::Put {
            lsn,
            chave: chave.as_str().as_bytes().to_vec(),
            valor: valor.as_slice().to_vec(),
        };
        estado.anexar(&registro).map_err(Self::falha_interna)?;
        estado.ultimo_lsn = lsn;
        if let Err(erro) = estado.store.inserir(chave, valor) {
            self.metricas.registrar_erro();
            return Err(erro);
        }
        Ok(())
    }

    fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        let estado = self.bloquear();
        estado.store.obter(chave)
    }

    fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        let mut estado = self.bloquear();
        if !estado.store.existe(chave.as_str()) {
            return Err(ErroArmazem::NaoEncontrado(chave.clone()));
        }
        let lsn = estado.ultimo_lsn.proximo();
        let registro = Registro::Delete {
            lsn,
            chave: chave.as_str().as_bytes().to_vec(),
        };
        estado.anexar(&registro).map_err(Self::falha_interna)?;
        estado.ultimo_lsn = lsn;
        estado.store.remover(chave)
    }

    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        let estado = self.bloquear();
        estado.store.listar(prefixo)
    }
}

/// Duplica `Arc` de `ErroPersist` não é necessário; a conversão para a borda
/// acontece na hora de abrir o servidor.
pub type ResultadoPersist<T> = Result<T, ErroPersist>;

fn erro_mapa(erro: armazem_mmap::ErroMapa) -> ErroPersist {
    use armazem_mmap::ErroMapa;
    match erro {
        ErroMapa::Io { caminho, erro } => ErroPersist::Io(format!("{}: {erro}", caminho.display())),
        ErroMapa::Wal(erro) => ErroPersist::Wal(erro),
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
            "armazem-persist-{}-{id}-{nome}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn chave(texto: &str) -> Chave {
        Chave::nova(texto).expect("chave")
    }

    fn valor(texto: &str) -> Valor {
        Valor::novo(texto.as_bytes().to_vec()).expect("valor")
    }

    #[test]
    fn reabre_e_recupera_estado_do_wal() {
        let dir = dir_temporario("reabre");
        {
            let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("abrir");
            p.inserir(chave("sku-1"), valor("abc")).expect("put");
            p.inserir(chave("sku-2"), valor("def")).expect("put");
            p.remover(&chave("sku-1")).expect("delete");
        }
        let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("reabrir");
        assert!(matches!(
            p.obter(&chave("sku-1")),
            Err(ErroArmazem::NaoEncontrado(_))
        ));
        assert_eq!(p.obter(&chave("sku-2")).expect("get").as_slice(), b"def");
        assert_eq!(p.ultimo_lsn(), Lsn::novo(3));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_descarta_segmentos_antigos_e_sobrevive_ao_reinicio() {
        let dir = dir_temporario("snapshot");
        {
            let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("abrir");
            for i in 0..20 {
                p.inserir(chave(&format!("sku-{i}")), valor("valor"))
                    .expect("put");
            }
            let lsn = p.tirar_snapshot().expect("snapshot");
            assert_eq!(lsn, Lsn::novo(20));
            p.inserir(chave("sku-20"), valor("depois")).expect("put");
        }
        let relatorio = Persistente::verificar(&dir).expect("verificar");
        assert!(relatorio.tem_snapshot);
        assert_eq!(relatorio.ultimo_lsn, Lsn::novo(21));
        let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("reabrir");
        assert_eq!(p.obter(&chave("sku-0")).expect("get").as_slice(), b"valor");
        assert_eq!(
            p.obter(&chave("sku-20")).expect("get").as_slice(),
            b"depois",
        );
        assert_eq!(p.ultimo_lsn(), Lsn::novo(21));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cauda_truncada_e_descartada_ao_reabrir() {
        let dir = dir_temporario("truncada");
        {
            let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("abrir");
            p.inserir(chave("sku-1"), valor("abc")).expect("put");
            p.inserir(chave("sku-2"), valor("def")).expect("put");
        }
        let segmentos = segmentos_do_diretorio(&dir).expect("segmentos");
        let ultimo = segmentos.last().expect("segmento").1.clone();
        let mut bytes = fs::read(&ultimo).expect("ler");
        bytes.truncate(bytes.len() - 3);
        fs::write(&ultimo, bytes).expect("gravar corte");

        let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("reabrir");
        assert_eq!(p.obter(&chave("sku-1")).expect("get").as_slice(), b"abc");
        assert!(matches!(
            p.obter(&chave("sku-2")),
            Err(ErroArmazem::NaoEncontrado(_))
        ));
        assert_eq!(p.ultimo_lsn(), Lsn::novo(1));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupcao_no_meio_do_log_da_erro_claro() {
        let dir = dir_temporario("corrupcao");
        {
            let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("abrir");
            p.inserir(chave("sku-1"), valor("abc")).expect("put");
            p.inserir(chave("sku-2"), valor("def")).expect("put");
        }
        let segmentos = segmentos_do_diretorio(&dir).expect("segmentos");
        let caminho = segmentos[0].1.clone();
        let mut bytes = fs::read(&caminho).expect("ler");
        bytes[25] ^= 0x01;
        fs::write(&caminho, bytes).expect("gravar");
        let erro = Persistente::abrir(&dir, 1, Fsync::Sempre)
            .err()
            .expect("erro");
        assert!(
            matches!(erro, ErroPersist::Wal(ErroWal::Corrupcao { .. })),
            "{erro}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_comprimido_usa_ffi_e_volta_igual() {
        let dir = dir_temporario("comprimido");
        let valor_repetido = Valor::novo(vec![b'x'; 200]).expect("valor");
        {
            let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("abrir");
            for i in 0..30 {
                p.inserir(chave(&format!("sku-{i}")), valor_repetido.clone())
                    .expect("put");
            }
            p.tirar_snapshot().expect("snapshot");
        }
        let snapshot = fs::read(dir.join(NOME_SNAPSHOT)).expect("snapshot");
        assert_eq!(
            snapshot.get(..4),
            Some(MAGIC_SNAPSHOT_COMPRIMIDO.as_slice())
        );
        let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("reabrir");
        assert_eq!(
            p.obter(&chave("sku-29")).expect("get").as_slice(),
            vec![b'x'; 200]
        );
        assert_eq!(p.ultimo_lsn(), Lsn::novo(30));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_legado_arms_continua_legivel() {
        let dir = dir_temporario("legado");
        fs::create_dir_all(&dir).expect("dir");
        let mut mapa = Mapa::new();
        mapa.insert(b"sku-1".to_vec(), b"abc".to_vec());
        let corpo = corpo_snapshot_v1(Lsn::novo(7), &mapa);
        let mut bytes = corpo.clone();
        let crc = armazem_wal::crc32c(&corpo);
        bytes.extend_from_slice(&crc.to_be_bytes());
        fs::write(dir.join(NOME_SNAPSHOT), bytes).expect("grava legado");

        let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("abrir legado");
        assert_eq!(p.obter(&chave("sku-1")).expect("get").as_slice(), b"abc");
        assert_eq!(p.ultimo_lsn(), Lsn::novo(7));
        let relatorio = Persistente::verificar_com_mmap(&dir).expect("verificar");
        assert!(relatorio.tem_snapshot);
        assert_eq!(relatorio.ultimo_lsn, Lsn::novo(7));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn verificacao_com_mmap_conta_mesmo_que_leitura_por_arquivo() {
        let dir = dir_temporario("mmap");
        {
            let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("abrir");
            p.inserir(chave("sku-1"), valor("abc")).expect("put");
            p.inserir(chave("sku-2"), valor("def")).expect("put");
            p.tirar_snapshot().expect("snapshot");
            p.inserir(chave("sku-3"), valor("ghi")).expect("put");
        }
        let por_arquivo = Persistente::verificar(&dir).expect("arquivo");
        let por_mapa = Persistente::verificar_com_mmap(&dir).expect("mmap");
        assert_eq!(por_arquivo, por_mapa);
        assert_eq!(por_mapa.ultimo_lsn, Lsn::novo(3));
        let _ = fs::remove_dir_all(&dir);
    }
}
