// TODO: implemente o store persistente sobre o WAL.
//
// Tarefas:
// 1. Crie StorePersistente com dir, File de append, Fsync, último LSN e
//    BTreeMap<String, Vec<u8>>.
// 2. Em `abrir`, leia wal.log se existir; aceite truncamento só na cauda
//    cortando o arquivo com set_len e propague corrupção no meio.
// 3. Em `inserir`, incremente o LSN, codifique o Put, escreva com write_all,
//    chame sync_data quando Fsync::Sempre e só então altere o mapa.
// 4. Em `remover`, não grave registro para chave ausente; para chave presente,
//    grave Delete, sincronize e remova do mapa.
// 5. Teste reabertura, truncamento da cauda e corrupção no meio usando um
//    diretório temporário único por teste.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-wal-formato-inicial.rs"]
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
        todo!("criar diretório, reabrir WAL, reproduzir mapa e abrir arquivo")
    }

    fn anexar(&mut self, registro: &Registro) -> Result<(), ErroStore> {
        todo!("escrever no arquivo e sincronizar conforme Fsync")
    }

    pub fn inserir(&mut self, chave: &str, valor: &[u8]) -> Result<(), ErroStore> {
        todo!("gravar Put antes de atualizar o mapa")
    }

    pub fn remover(&mut self, chave: &str) -> Result<bool, ErroStore> {
        todo!("gravar Delete somente se a chave existir")
    }

    pub fn obter(&self, chave: &str) -> Option<&[u8]> {
        todo!("consultar o mapa em memória")
    }

    pub fn listar(&self) -> Vec<&str> {
        todo!("devolver as chaves em ordem")
    }

    pub fn ultimo_lsn(&self) -> u64 {
        todo!("devolver o último LSN aplicado")
    }

    pub fn caminho_wal(&self) -> PathBuf {
        todo!("montar dir/wal.log")
    }
}
