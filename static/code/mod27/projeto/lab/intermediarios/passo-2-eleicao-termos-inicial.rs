// TODO: implemente termos, eleição e commit no estilo Raft sobre o passo 1.
//
// Tarefas:
// 1. Reuse Log, Entrada, Comando, NOS e QUORUM do passo 1 via `#[path]`.
// 2. Defina Estado, ErroRaft, NoRaft e ClusterRaft com nós, partição e
//    histórico de líderes eleitos.
// 3. `iniciar_eleicao` incrementa o termo, vota em si, pede votos aos nós
//    alcançáveis e só vira líder com QUORUM votos e log atualizado.
//    Um nó só vota em candidato com log pelo menos tão atualizado.
// 4. `replicar` anexa no líder, copia o log para os seguidores (truncando
//    conflitos), confirma com QUORUM e propaga o commit.
// 5. `sincronizar` reenvia pendências e confirma a última entrada se houver
//    quórum.
// 6. Teste eleição, réplica, partição do líder, candidato desatualizado,
//    renúncia por termo maior, falta de quórum, nó que não é líder e
//    unicidade de líder por termo.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-log-replicado-inicial.rs"]
pub mod base;

use base::{Comando, Entrada, Log, NOS, QUORUM};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Seguidor,
    Candidato,
    Lider,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroRaft {
    NaoELider,
    SemQuorum,
    LiderancaPerdida,
}

#[derive(Debug)]
pub struct NoRaft {
    pub id: usize,
    pub termo: u64,
    pub votou_para: Option<usize>,
    pub estado: Estado,
    pub log: Log,
    pub estado_maquina: BTreeMap<String, String>,
}

impl NoRaft {
    pub fn novo(id: usize) -> Self {
        todo!("criar nó seguidor com termo 0 e log vazio")
    }
}

#[derive(Debug)]
pub struct ClusterRaft {
    pub nos: Vec<NoRaft>,
    pub particionados: Vec<bool>,
    pub lideres_eleitos: Vec<(u64, usize)>,
}

impl ClusterRaft {
    pub fn novo() -> Self {
        todo!("criar NOS nós e vetor de partição")
    }

    pub fn particionar(&mut self, id: usize) {
        todo!("marcar nó como particionado")
    }

    pub fn curar(&mut self, id: usize) {
        todo!("remover nó da partição")
    }

    pub fn iniciar_eleicao(&mut self, id: usize) -> bool {
        todo!("incrementar termo, pedir votos e verificar QUORUM e log atualizado")
    }

    pub fn replicar(
        &mut self,
        lider_id: usize,
        chave: &str,
        valor: &str,
    ) -> Result<u64, ErroRaft> {
        todo!("anexar no líder, replicar com truncamento de conflito e confirmar")
    }

    pub fn sincronizar(&mut self, lider_id: usize) -> Result<(), ErroRaft> {
        todo!("replicar pendências e confirmar última entrada se houver quórum")
    }

    pub fn lider_atual(&self) -> Option<(u64, usize)> {
        todo!("maior líder ativo por termo")
    }

    pub fn estado_igual(&self) -> bool {
        todo!("todos os nós têm o mesmo estado aplicado")
    }

    pub fn termos_com_lider(&self) -> BTreeSet<u64> {
        todo!("termos em que houve líder eleito")
    }
}
