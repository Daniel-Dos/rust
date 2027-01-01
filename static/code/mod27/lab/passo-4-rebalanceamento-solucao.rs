//! Passo 4 do laboratório do Módulo 09: consistent hashing, nós virtuais e
//! plano de migração de chaves.
//!
//! Rode com `rustc --edition 2024 --test passo-4-rebalanceamento-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-3-snapshot-recuperacao-solucao.rs"]
pub mod base3;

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

    pub fn nos(&self) -> &BTreeSet<String> {
        &self.nos
    }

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

pub fn planejar_rebalanceamento(
    antes: &Anel,
    depois: &Anel,
    chaves: &[String],
) -> Vec<Migracao> {
    let mut migracoes = Vec::new();
    for chave in chaves {
        let de = antes.responsavel(chave);
        let para = depois.responsavel(chave);
        if let (Some(de), Some(para)) = (de, para) {
            if de != para {
                migracoes.push(Migracao {
                    chave: chave.clone(),
                    de: de.to_owned(),
                    para: para.to_owned(),
                });
            }
        }
    }
    migracoes.sort_by(|a, b| a.chave.cmp(&b.chave));
    migracoes
}

fn chaves_de_teste() -> Vec<String> {
    (0..1200).map(|i| format!("sku-{i:04}")).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn anel_com(nos: &[&str], replicas: usize) -> Anel {
        let mut anel = Anel::novo(replicas);
        for no in nos {
            anel.adicionar(no);
        }
        anel
    }

    #[test]
    fn mesma_chave_cai_sempre_no_mesmo_no() {
        let anel = anel_com(&["no-a", "no-b", "no-c"], 50);
        for chave in ["sku-1", "sku-2", "qualquer-chave"] {
            let primeiro = anel.responsavel(chave).map(ToOwned::to_owned);
            let segundo = anel.responsavel(chave).map(ToOwned::to_owned);
            assert_eq!(primeiro, segundo);
            assert!(primeiro.is_some());
        }
    }

    #[test]
    fn nos_virtuais_melhoram_o_equilibrio() {
        let chaves = chaves_de_teste();
        let sem = anel_com(&["no-a", "no-b", "no-c"], 1);
        let com = anel_com(&["no-a", "no-b", "no-c"], 100);
        let dist_sem = sem.distribuicao(&chaves);
        let dist_com = com.distribuicao(&chaves);
        let max_sem = *dist_sem.values().max().unwrap();
        let max_com = *dist_com.values().max().unwrap();
        let min_com = *dist_com.values().min().unwrap();
        assert_eq!(dist_com.values().sum::<usize>(), chaves.len());
        assert!(max_com < max_sem);
        assert!(min_com > 0);
    }

    #[test]
    fn adicionar_no_move_apenas_chaves_para_o_no_novo() {
        let chaves = chaves_de_teste();
        let antes = anel_com(&["no-a", "no-b", "no-c"], 100);
        let depois = anel_com(&["no-a", "no-b", "no-c", "no-d"], 100);
        let migracoes = planejar_rebalanceamento(&antes, &depois, &chaves);
        assert!(!migracoes.is_empty());
        assert!(migracoes.iter().all(|m| m.para == "no-d"));
        assert!(migracoes.len() < chaves.len() / 2);
        assert_eq!(
            migracoes.len(),
            depois
                .distribuicao(&chaves)
                .get("no-d")
                .copied()
                .unwrap()
        );
    }

    #[test]
    fn remover_no_migra_suas_chaves_para_os_restantes() {
        let chaves = chaves_de_teste();
        let antes = anel_com(&["no-a", "no-b", "no-c", "no-d"], 100);
        let mut depois = antes.clone();
        depois.remover("no-b");
        let migracoes = planejar_rebalanceamento(&antes, &depois, &chaves);
        assert!(!migracoes.is_empty());
        assert!(migracoes.iter().all(|m| m.de == "no-b" && m.para != "no-b"));
        assert_eq!(
            migracoes.len(),
            antes.distribuicao(&chaves).get("no-b").copied().unwrap()
        );
        assert_eq!(depois.distribuicao(&chaves).values().sum::<usize>(), chaves.len());
        assert!(!depois.nos().contains("no-b"));
    }

    #[test]
    fn plano_e_ordenado_e_deterministico() {
        let chaves = chaves_de_teste();
        let antes = anel_com(&["no-a", "no-b", "no-c"], 100);
        let depois = anel_com(&["no-a", "no-b", "no-d"], 100);
        let a = planejar_rebalanceamento(&antes, &depois, &chaves);
        let b = planejar_rebalanceamento(&antes, &depois, &chaves);
        assert_eq!(a, b);
        assert!(a.windows(2).all(|par| par[0].chave <= par[1].chave));
    }

    #[test]
    fn anel_vazio_e_no_repetido_sao_tratados() {
        let mut anel = Anel::novo(10);
        assert_eq!(anel.responsavel("sku-1"), None);
        anel.adicionar("no-a");
        let pontos = anel.pontos.len();
        anel.adicionar("no-a");
        assert_eq!(anel.pontos.len(), pontos);
        anel.remover("no-a");
        assert_eq!(anel.responsavel("sku-1"), None);
    }
}
