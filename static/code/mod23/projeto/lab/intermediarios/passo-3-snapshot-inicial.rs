// TODO: implemente segmentos rotativos, snapshot e replay.
//
// Tarefas:
// 1. Nomeie segmentos como wal-000000000001.log e abra um novo quando o
//    segmento ativo passar do limite de bytes.
// 2. Codifique o snapshot com magic ARMS, último LSN, quantidade de chaves,
//    entradas prefixadas por tamanho e CRC32C no fim.
// 3. Em `tirar_snapshot`, sincronize o segmento ativo, grave o snapshot em
//    temporário, chame sync_all, renomeie, sincronize o diretório, rotacione e
//    apague os segmentos cobertos.
// 4. Em `abrir`, carregue o snapshot, valide CRC, leia segmentos em ordem de
//    id, aceite truncamento só no último e aplique registros com LSN maior.
// 5. Teste snapshot com novos registros depois, segmento descartado,
//    snapshot corrompido e cauda truncada no último segmento.

#![allow(dead_code, unused_variables)]

#[path = "passo-2-store-persistente-inicial.rs"]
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
    todo!("formatar wal-{id:012}.log")
}

pub fn listar_segmentos(dir: &Path) -> io::Result<Vec<(u64, PathBuf)>> {
    todo!("listar wal-NNNNNNNNNNNN.log ordenados por id")
}

fn sincronizar_diretorio(dir: &Path) -> io::Result<()> {
    todo!("abrir o diretório e chamar sync_all")
}

fn codificar_snapshot(lsn: Lsn, mapa: &Mapa) -> Vec<u8> {
    todo!("serializar ARMS, lsn, quantidade, entradas e CRC32C")
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Option<u16> {
    todo!("ler u16 em big-endian com verificação de limites")
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    todo!("ler u32 em big-endian com verificação de limites")
}

pub fn decodificar_snapshot(bytes: &[u8]) -> Result<(Lsn, Mapa), ErroSnapshot> {
    todo!("validar magic, CRC e decodificar todas as entradas")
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
        todo!("reconstruir snapshot e segmentos, cortando só cauda do último")
    }

    fn abrir_novo_segmento(&mut self) -> io::Result<()> {
        todo!("sincronizar ativo e abrir o próximo wal-NNNNNNNNNNNN.log")
    }

    fn anexar(&mut self, registro: &Registro) -> Result<(), ErroSnapshot> {
        todo!("rotacionar se necessário, escrever e sincronizar")
    }

    pub fn inserir(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), ErroSnapshot> {
        todo!("gravar Put no segmento antes de atualizar o mapa")
    }

    pub fn remover(&mut self, chave: &[u8]) -> Result<bool, ErroSnapshot> {
        todo!("gravar Delete somente se a chave existir")
    }

    pub fn obter(&self, chave: &[u8]) -> Option<&[u8]> {
        todo!("consultar o mapa em memória")
    }

    pub fn ultimo_lsn(&self) -> Lsn {
        todo!("devolver o último LSN aplicado")
    }

    /// Grava o snapshot, rotaciona o segmento e apaga os segmentos cobertos.
    pub fn tirar_snapshot(&mut self) -> Result<Lsn, ErroSnapshot> {
        todo!("gravar snapshot atômico, rotacionar e descartar segmentos cobertos")
    }
}
