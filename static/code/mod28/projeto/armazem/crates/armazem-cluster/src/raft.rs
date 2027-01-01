//! Raft didático: eleição por termo, votos com checagem de log atualizado,
//! replicação de log e commit por maioria.

use crate::log::{Comando, Entrada, Log, NOS, QUORUM};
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

#[derive(Debug, Clone)]
pub struct NoRaft {
    pub id: usize,
    pub termo: u64,
    pub votou_para: Option<usize>,
    pub estado: Estado,
    pub log: Log,
    pub estado_maquina: BTreeMap<String, String>,
}

impl NoRaft {
    #[must_use]
    pub fn novo(id: usize) -> Self {
        Self {
            id,
            termo: 0,
            votou_para: None,
            estado: Estado::Seguidor,
            log: Log::default(),
            estado_maquina: BTreeMap::new(),
        }
    }

    fn aplicar(&mut self) {
        let commit = self.log.commit_index;
        self.log.aplicar_ate(commit, &mut self.estado_maquina);
    }
}

#[derive(Debug)]
pub struct ClusterRaft {
    pub nos: Vec<NoRaft>,
    pub particionados: Vec<bool>,
    pub lideres_eleitos: Vec<(u64, usize)>,
}

impl ClusterRaft {
    #[must_use]
    pub fn novo() -> Self {
        Self {
            nos: (0..NOS).map(NoRaft::novo).collect(),
            particionados: vec![false; NOS],
            lideres_eleitos: Vec::new(),
        }
    }

    pub fn particionar(&mut self, id: usize) {
        self.particionados[id] = true;
    }

    pub fn curar(&mut self, id: usize) {
        self.particionados[id] = false;
    }

    fn request_vote(
        &mut self,
        peer: usize,
        candidato: usize,
        termo: u64,
        ultimo_indice: u64,
        ultimo_termo: u64,
    ) -> (bool, u64) {
        let no = &mut self.nos[peer];
        if termo < no.termo {
            return (false, no.termo);
        }
        if termo > no.termo {
            no.termo = termo;
            no.estado = Estado::Seguidor;
            no.votou_para = None;
        }
        let atualizado = ultimo_termo > no.log.ultimo_termo()
            || (ultimo_termo == no.log.ultimo_termo() && ultimo_indice >= no.log.ultimo_indice());
        let pode_votar = no.votou_para.is_none() || no.votou_para == Some(candidato);
        if pode_votar && atualizado {
            no.votou_para = Some(candidato);
            (true, no.termo)
        } else {
            (false, no.termo)
        }
    }

    pub fn iniciar_eleicao(&mut self, id: usize) -> bool {
        if self.particionados[id] || self.nos[id].estado == Estado::Lider {
            return false;
        }
        let termo = {
            let no = &mut self.nos[id];
            no.termo += 1;
            no.estado = Estado::Candidato;
            no.votou_para = Some(id);
            no.termo
        };
        let ultimo_indice = self.nos[id].log.ultimo_indice();
        let ultimo_termo = self.nos[id].log.ultimo_termo();
        let mut votos = 1;
        let mut maior_termo = termo;
        for peer in 0..NOS {
            if peer == id || self.particionados[peer] {
                continue;
            }
            let (votou, termo_peer) =
                self.request_vote(peer, id, termo, ultimo_indice, ultimo_termo);
            maior_termo = maior_termo.max(termo_peer);
            if votou {
                votos += 1;
            }
        }
        if maior_termo > termo {
            let no = &mut self.nos[id];
            no.termo = maior_termo;
            no.estado = Estado::Seguidor;
            no.votou_para = None;
            return false;
        }
        if votos >= QUORUM {
            self.nos[id].estado = Estado::Lider;
            self.lideres_eleitos.push((termo, id));
            true
        } else {
            false
        }
    }

    fn replicar_peer(&mut self, peer: usize, lider_id: usize) -> Result<bool, u64> {
        if self.particionados[peer] {
            return Ok(false);
        }
        let lider_termo = self.nos[lider_id].termo;
        let lider_log = self.nos[lider_id].log.entradas.clone();
        let lider_commit = self.nos[lider_id].log.commit_index;

        let peer_no = &mut self.nos[peer];
        if peer_no.termo > lider_termo {
            return Err(peer_no.termo);
        }
        if lider_termo > peer_no.termo {
            peer_no.termo = lider_termo;
            peer_no.estado = Estado::Seguidor;
            peer_no.votou_para = None;
        }
        if peer_no.estado == Estado::Lider {
            peer_no.estado = Estado::Seguidor;
        }
        let mut iguais = 0;
        while iguais < peer_no.log.entradas.len()
            && iguais < lider_log.len()
            && peer_no.log.entradas[iguais] == lider_log[iguais]
        {
            iguais += 1;
        }
        if iguais < peer_no.log.entradas.len() {
            let corte = iguais as u64 + 1;
            peer_no.log.truncar_desde(corte);
        }
        if iguais < lider_log.len() {
            peer_no.log.entradas.extend_from_slice(&lider_log[iguais..]);
        }
        let commit = lider_commit.min(peer_no.log.ultimo_indice());
        if commit > peer_no.log.commit_index {
            peer_no.log.commit_index = commit;
        }
        peer_no.aplicar();
        Ok(peer_no.log.ultimo_indice() == lider_log.len() as u64)
    }

    fn replicar_para_todos(&mut self, lider_id: usize) -> usize {
        let mut replicados = 1;
        let mut termo_maior = 0;
        for peer in 0..NOS {
            if peer == lider_id {
                continue;
            }
            match self.replicar_peer(peer, lider_id) {
                Ok(true) => replicados += 1,
                Ok(false) => {}
                Err(termo) => termo_maior = termo_maior.max(termo),
            }
        }
        if termo_maior > self.nos[lider_id].termo {
            let lider = &mut self.nos[lider_id];
            lider.termo = termo_maior;
            lider.estado = Estado::Seguidor;
            lider.votou_para = None;
        }
        replicados
    }

    fn propagar_commit(&mut self, lider_id: usize) {
        let commit = self.nos[lider_id].log.commit_index;
        for peer in 0..NOS {
            if peer == lider_id || self.particionados[peer] {
                continue;
            }
            let peer_no = &mut self.nos[peer];
            let commit_peer = commit.min(peer_no.log.ultimo_indice());
            if commit_peer > peer_no.log.commit_index {
                peer_no.log.commit_index = commit_peer;
            }
            peer_no.aplicar();
        }
    }

    /// # Errors
    /// Devolve `NaoELider`, `SemQuorum` ou `LiderancaPerdida`.
    pub fn replicar(&mut self, lider_id: usize, chave: &str, valor: &str) -> Result<u64, ErroRaft> {
        if self.nos[lider_id].estado != Estado::Lider {
            return Err(ErroRaft::NaoELider);
        }
        let termo = self.nos[lider_id].termo;
        let indice = self.nos[lider_id].log.anexar(
            Comando::Inserir {
                chave: chave.to_owned(),
                valor: valor.to_owned(),
            },
            termo,
        );
        let replicados = self.replicar_para_todos(lider_id);
        if self.nos[lider_id].estado != Estado::Lider {
            return Err(ErroRaft::LiderancaPerdida);
        }
        if replicados < QUORUM {
            return Err(ErroRaft::SemQuorum);
        }
        self.nos[lider_id].log.commit_index = indice;
        self.nos[lider_id].aplicar();
        self.propagar_commit(lider_id);
        Ok(indice)
    }

    /// # Errors
    /// Devolve `NaoELider`, `SemQuorum` ou `LiderancaPerdida`.
    pub fn sincronizar(&mut self, lider_id: usize) -> Result<(), ErroRaft> {
        if self.nos[lider_id].estado != Estado::Lider {
            return Err(ErroRaft::NaoELider);
        }
        let replicados = self.replicar_para_todos(lider_id);
        if self.nos[lider_id].estado != Estado::Lider {
            return Err(ErroRaft::LiderancaPerdida);
        }
        if replicados < QUORUM {
            return Err(ErroRaft::SemQuorum);
        }
        let indice = self.nos[lider_id].log.ultimo_indice();
        if indice > self.nos[lider_id].log.commit_index {
            self.nos[lider_id].log.commit_index = indice;
            self.nos[lider_id].aplicar();
            self.propagar_commit(lider_id);
        }
        Ok(())
    }

    #[must_use]
    pub fn lider_atual(&self) -> Option<(u64, usize)> {
        self.nos
            .iter()
            .filter(|no| no.estado == Estado::Lider)
            .map(|no| (no.termo, no.id))
            .max()
    }

    #[must_use]
    pub fn estado_igual(&self) -> bool {
        self.nos
            .iter()
            .all(|no| no.estado_maquina == self.nos[0].estado_maquina)
    }

    #[must_use]
    pub fn termos_com_lider(&self) -> BTreeSet<u64> {
        self.lideres_eleitos
            .iter()
            .map(|(termo, _)| *termo)
            .collect()
    }
}

pub fn entradas_iguais(a: &[Entrada], b: &[Entrada]) -> bool {
    a == b
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn eleicao_e_replicacao() {
        let mut cluster = ClusterRaft::novo();
        assert!(cluster.iniciar_eleicao(1));
        assert_eq!(cluster.lider_atual(), Some((1, 1)));
        assert_eq!(cluster.replicar(1, "a", "1").unwrap(), 1);
        assert!(cluster.estado_igual());
    }

    #[test]
    fn particao_e_novo_lider() {
        let mut cluster = ClusterRaft::novo();
        cluster.iniciar_eleicao(1);
        cluster.replicar(1, "a", "1").unwrap();
        cluster.particionar(1);
        assert!(cluster.iniciar_eleicao(2));
        assert_eq!(cluster.lider_atual(), Some((2, 2)));
        cluster.replicar(2, "b", "2").unwrap();
        cluster.curar(1);
        assert!(!cluster.iniciar_eleicao(1));
        assert!(cluster.iniciar_eleicao(0));
        cluster.sincronizar(0).unwrap();
        assert!(cluster.estado_igual());
        assert_eq!(cluster.nos[1].log.applied_index, 2);
    }

    #[test]
    fn sem_quorum_nao_commita() {
        let mut cluster = ClusterRaft::novo();
        cluster.iniciar_eleicao(1);
        cluster.particionar(0);
        cluster.particionar(2);
        assert_eq!(cluster.replicar(1, "a", "1"), Err(ErroRaft::SemQuorum));
        assert_eq!(cluster.nos[1].log.commit_index, 0);
    }
}
