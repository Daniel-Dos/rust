//! Consistent hashing com nós virtuais e plano de migração.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migracao {
    pub chave: String,
    pub de: String,
    pub para: String,
}

#[derive(Debug, Clone)]
pub struct Anel {
    replicas: usize,
    pontos: BTreeMap<u64, String>,
    nos: BTreeSet<String>,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn hash(bytes: &[u8]) -> u64 {
    let mut z = fnv1a(bytes).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Anel {
    #[must_use]
    pub fn novo(replicas: usize) -> Self {
        Self {
            replicas,
            pontos: BTreeMap::new(),
            nos: BTreeSet::new(),
        }
    }

    pub fn adicionar(&mut self, no: &str) {
        if !self.nos.insert(no.to_owned()) {
            return;
        }
        for i in 0..self.replicas {
            let ponto = hash(format!("{no}#{i}").as_bytes());
            self.pontos.insert(ponto, no.to_owned());
        }
    }

    pub fn remover(&mut self, no: &str) {
        if !self.nos.remove(no) {
            return;
        }
        self.pontos.retain(|_, dono| dono != no);
    }

    #[must_use]
    pub fn nos(&self) -> &BTreeSet<String> {
        &self.nos
    }

    #[must_use]
    pub fn responsavel(&self, chave: &str) -> Option<&str> {
        if self.pontos.is_empty() {
            return None;
        }
        let alvo = hash(chave.as_bytes());
        self.pontos
            .range(alvo..)
            .next()
            .or_else(|| self.pontos.iter().next())
            .map(|(_, dono)| dono.as_str())
    }

    #[must_use]
    pub fn distribuicao(&self, chaves: &[String]) -> BTreeMap<String, usize> {
        let mut contagem = BTreeMap::new();
        for chave in chaves {
            if let Some(dono) = self.responsavel(chave) {
                *contagem.entry(dono.to_owned()).or_insert(0) += 1;
            }
        }
        contagem
    }
}

#[must_use]
pub fn planejar_rebalanceamento(antes: &Anel, depois: &Anel, chaves: &[String]) -> Vec<Migracao> {
    let mut migracoes = Vec::new();
    for chave in chaves {
        if let (Some(de), Some(para)) = (antes.responsavel(chave), depois.responsavel(chave))
            && de != para
        {
            migracoes.push(Migracao {
                chave: chave.clone(),
                de: de.to_owned(),
                para: para.to_owned(),
            });
        }
    }
    migracoes.sort_by(|a, b| a.chave.cmp(&b.chave));
    migracoes
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn adicionar_no_move_minoria_e_para_o_no_novo() {
        let chaves: Vec<String> = (0..1200).map(|i| format!("sku-{i:04}")).collect();
        let mut antes = Anel::novo(100);
        for no in ["no-a", "no-b", "no-c"] {
            antes.adicionar(no);
        }
        let mut depois = antes.clone();
        depois.adicionar("no-d");
        let migracoes = planejar_rebalanceamento(&antes, &depois, &chaves);
        assert!(!migracoes.is_empty());
        assert!(migracoes.iter().all(|m| m.para == "no-d"));
        assert!(migracoes.len() < chaves.len() / 2);
    }
}
