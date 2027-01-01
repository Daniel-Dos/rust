//! Passo 1 do laboratório do Módulo 09: log replicado líder-seguidor.
//!
//! Três nós em um cluster com líder fixo: o líder anexa entradas, replica para
//! os seguidores, confirma com maioria e aplica até `commit_index`. A partição
//! de nós é simulada de forma determinística.
//! Rode com `rustc --edition 2024 --test passo-1-log-replicado-solucao.rs`.

#![allow(dead_code)]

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
        self.entradas
            .last()
            .map(|e| e.indice)
            .unwrap_or(self.primeiro_indice - 1)
    }

    pub fn ultimo_termo(&self) -> u64 {
        self.entradas.last().map(|e| e.termo).unwrap_or(0)
    }

    pub fn anexar(&mut self, comando: Comando, termo: u64) -> u64 {
        let indice = self.ultimo_indice() + 1;
        self.entradas.push(Entrada {
            indice,
            termo,
            comando,
        });
        indice
    }

    pub fn entrada(&self, indice: u64) -> Option<&Entrada> {
        if indice < self.primeiro_indice {
            return None;
        }
        self.entradas
            .get((indice - self.primeiro_indice) as usize)
            .filter(|e| e.indice == indice)
    }

    pub fn truncar_desde(&mut self, indice: u64) {
        self.entradas.retain(|e| e.indice < indice);
        self.commit_index = self.commit_index.min(self.ultimo_indice());
        self.applied_index = self.applied_index.min(self.commit_index);
    }

    pub fn aplicar_ate(&mut self, commit: u64, estado: &mut BTreeMap<String, String>) -> usize {
        let commit = commit.min(self.ultimo_indice());
        if commit > self.commit_index {
            self.commit_index = commit;
        }
        let mut aplicadas = 0;
        while self.applied_index < self.commit_index {
            self.applied_index += 1;
            if let Some(entrada) = self.entrada(self.applied_index).cloned() {
                match entrada.comando {
                    Comando::Inserir { chave, valor } => {
                        estado.insert(chave, valor);
                    }
                }
                aplicadas += 1;
            }
        }
        aplicadas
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
        Self {
            termo: 1,
            lider: Log::default(),
            estado_lider: BTreeMap::new(),
            seguidores: (0..NOS - 1).map(|_| Seguidor::default()).collect(),
            particionados: vec![false; NOS],
        }
    }

    pub fn particionar(&mut self, no: usize) {
        self.particionados[no] = true;
    }

    pub fn curar(&mut self, no: usize) {
        self.particionados[no] = false;
    }

    fn enviar_para(&mut self, seg: usize) {
        if self.particionados[seg + 1] {
            return;
        }
        let inicio = self.seguidores[seg].match_index + 1;
        let pendentes: Vec<Entrada> = self
            .lider
            .entradas
            .iter()
            .filter(|e| e.indice >= inicio)
            .cloned()
            .collect();
        if !pendentes.is_empty() {
            let seguidor = &mut self.seguidores[seg];
            seguidor.log.entradas.extend(pendentes);
            seguidor.match_index = seguidor.log.ultimo_indice();
        }
        let commit = self.lider.commit_index;
        let seguidor = &mut self.seguidores[seg];
        seguidor.log.aplicar_ate(commit, &mut seguidor.estado);
    }

    fn aplicar_e_propagar(&mut self) {
        let commit = self.lider.commit_index;
        self.lider.aplicar_ate(commit, &mut self.estado_lider);
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
    }

    fn acks_para(&self, indice: u64) -> usize {
        let mut acks = 1;
        for seg in 0..self.seguidores.len() {
            if !self.particionados[seg + 1] && self.seguidores[seg].match_index >= indice {
                acks += 1;
            }
        }
        acks
    }

    pub fn propor(&mut self, chave: &str, valor: &str) -> Result<u64, ErroReplicacao> {
        let indice = self.lider.anexar(
            Comando::Inserir {
                chave: chave.to_owned(),
                valor: valor.to_owned(),
            },
            self.termo,
        );
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
        if self.acks_para(indice) >= QUORUM {
            self.lider.commit_index = indice;
            self.aplicar_e_propagar();
            Ok(indice)
        } else {
            Err(ErroReplicacao::SemQuorum)
        }
    }

    pub fn sincronizar(&mut self) {
        for seg in 0..self.seguidores.len() {
            self.enviar_para(seg);
        }
        let ultimo = self.lider.ultimo_indice();
        if ultimo > self.lider.commit_index && self.acks_para(ultimo) >= QUORUM {
            self.lider.commit_index = ultimo;
            self.aplicar_e_propagar();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lider_replica_e_aplica_em_todos() {
        let mut cluster = ClusterLog::novo();
        let indice = cluster.propor("a", "1").unwrap();
        assert_eq!(indice, 1);
        assert_eq!(cluster.lider.commit_index, 1);
        assert_eq!(cluster.lider.applied_index, 1);
        assert_eq!(cluster.estado_lider.get("a").map(String::as_str), Some("1"));
        for seguidor in &cluster.seguidores {
            assert_eq!(seguidor.log.applied_index, 1);
            assert_eq!(seguidor.estado.get("a").map(String::as_str), Some("1"));
        }
    }

    #[test]
    fn particao_de_um_no_permite_quorum_e_sincroniza_depois() {
        let mut cluster = ClusterLog::novo();
        cluster.propor("a", "1").unwrap();
        cluster.particionar(2);
        let indice = cluster.propor("b", "2").unwrap();
        assert_eq!(indice, 2);
        assert_eq!(cluster.seguidores[1].log.applied_index, 1);
        assert_eq!(cluster.lider.applied_index, 2);

        cluster.curar(2);
        cluster.sincronizar();
        assert_eq!(cluster.seguidores[1].log.applied_index, 2);
        assert_eq!(cluster.seguidores[1].estado.get("b").map(String::as_str), Some("2"));
    }

    #[test]
    fn particao_de_dois_nos_nao_confirma_e_entrada_pendente_commita_ao_curar() {
        let mut cluster = ClusterLog::novo();
        cluster.propor("a", "1").unwrap();
        cluster.propor("b", "2").unwrap();
        cluster.particionar(1);
        cluster.particionar(2);
        assert_eq!(cluster.propor("c", "3"), Err(ErroReplicacao::SemQuorum));
        assert_eq!(cluster.lider.ultimo_indice(), 3);
        assert_eq!(cluster.lider.commit_index, 2);
        assert_eq!(cluster.lider.applied_index, 2);

        cluster.curar(1);
        cluster.curar(2);
        cluster.sincronizar();
        assert_eq!(cluster.lider.commit_index, 3);
        assert_eq!(cluster.lider.applied_index, 3);
        assert_eq!(cluster.estado_lider.get("c").map(String::as_str), Some("3"));
        for seguidor in &cluster.seguidores {
            assert_eq!(seguidor.log.applied_index, 3);
        }
    }

    #[test]
    fn applied_index_nunca_ultrapassa_commit_index() {
        let mut cluster = ClusterLog::novo();
        cluster.propor("a", "1").unwrap();
        cluster.particionar(1);
        cluster.particionar(2);
        let _ = cluster.propor("b", "2");
        assert!(cluster.lider.applied_index <= cluster.lider.commit_index);
        assert!(cluster.lider.commit_index <= cluster.lider.ultimo_indice());
        for seguidor in &cluster.seguidores {
            assert!(seguidor.log.applied_index <= seguidor.log.commit_index);
            assert!(seguidor.log.commit_index <= seguidor.log.ultimo_indice());
        }
    }
}
