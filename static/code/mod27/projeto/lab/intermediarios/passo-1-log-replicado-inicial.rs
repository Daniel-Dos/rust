// TODO: implemente o log replicado líder-seguidor do Módulo 09.
//
// Tarefas:
// 1. Defina NOS=3, QUORUM=2, Comando, Entrada e Log com ultimo_indice,
//    ultimo_termo, anexar, entrada, truncar_desde e aplicar_ate.
// 2. Implemente ClusterLog com líder fixo (nó 0), dois seguidores e
//    particionados; `propor` anexa no líder, replica entradas pendentes,
//    confirma com QUORUM acks e aplica até commit_index.
// 3. `sincronizar` reenvia pendências e confirma a última entrada se agora
//    houver quórum.
// 4. Teste replicação normal, um nó fora com sincronização posterior,
//    falta de quórum com dois nós fora e monotonicidade de applied_index.

#![allow(dead_code, unused_variables)]

use std::collections::BTreeMap;

pub const NOS: usize = 3;
pub const QUORUM: usize = NOS / 2 + 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comando {
    Inserir { chave: String, valor: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub indice: u64,
    pub termo: u64,
    pub comando: Comando,
}

#[derive(Debug, Clone)]
pub struct Log {
    pub entradas: Vec<Entrada>,
    pub commit_index: u64,
    pub applied_index: u64,
    pub primeiro_indice: u64,
}

impl Default for Log {
    fn default() -> Self {
        Self {
            entradas: Vec::new(),
            commit_index: 0,
            applied_index: 0,
            primeiro_indice: 1,
        }
    }
}

impl Log {
    pub fn ultimo_indice(&self) -> u64 {
        todo!("maior índice presente no log ou primeiro_indice - 1")
    }

    pub fn ultimo_termo(&self) -> u64 {
        todo!("termo da última entrada ou 0")
    }

    pub fn anexar(&mut self, comando: Comando, termo: u64) -> u64 {
        todo!("adicionar entrada no próximo índice")
    }

    pub fn entrada(&self, indice: u64) -> Option<&Entrada> {
        todo!("buscar entrada pelo índice")
    }

    pub fn truncar_desde(&mut self, indice: u64) {
        todo!("remover entradas a partir do índice")
    }

    pub fn aplicar_ate(&mut self, commit: u64, estado: &mut BTreeMap<String, String>) -> usize {
        todo!("aplicar entradas entre applied_index e commit_index")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroReplicacao {
    SemQuorum,
}

#[derive(Debug, Default)]
pub struct Seguidor {
    pub log: Log,
    pub estado: BTreeMap<String, String>,
    pub match_index: u64,
}

#[derive(Debug)]
pub struct ClusterLog {
    pub termo: u64,
    pub lider: Log,
    pub estado_lider: BTreeMap<String, String>,
    pub seguidores: Vec<Seguidor>,
    pub particionados: Vec<bool>,
}

impl ClusterLog {
    pub fn novo() -> Self {
        todo!("criar líder, dois seguidores e vetor de partição")
    }

    pub fn particionar(&mut self, no: usize) {
        todo!("marcar nó como particionado")
    }

    pub fn curar(&mut self, no: usize) {
        todo!("remover nó da partição")
    }

    pub fn propor(&mut self, chave: &str, valor: &str) -> Result<u64, ErroReplicacao> {
        todo!("anexar no líder, replicar e confirmar com QUORUM")
    }

    pub fn sincronizar(&mut self) {
        todo!("replicar pendências e confirmar se houver quórum")
    }
}
