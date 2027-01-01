//! Consistent hashing com nós virtuais, migração mínima de chaves e remoção
//! de membros.
//!
//! O hash é FNV-1a para o resultado ser estável entre execuções.

use std::collections::{BTreeMap, BTreeSet};

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Mistura o FNV-1a para espalhar melhor os bits no anel.
fn hash(bytes: &[u8]) -> u64 {
    let mut z = fnv1a(bytes).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Clone)]
struct Anel {
    replicas: usize,
    pontos: BTreeMap<u64, String>,
    nos: BTreeSet<String>,
}

impl Anel {
    fn novo(replicas: usize) -> Self {
        Self {
            replicas,
            pontos: BTreeMap::new(),
            nos: BTreeSet::new(),
        }
    }

    fn adicionar(&mut self, no: &str) {
        if !self.nos.insert(no.to_owned()) {
            return;
        }
        for i in 0..self.replicas {
            let ponto = hash(format!("{no}#{i}").as_bytes());
            self.pontos.insert(ponto, no.to_owned());
        }
    }

    fn remover(&mut self, no: &str) {
        if !self.nos.remove(no) {
            return;
        }
        self.pontos.retain(|_, dono| dono != no);
    }

    fn responsavel(&self, chave: &str) -> Option<&str> {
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

    fn distribuicao(&self, chaves: &[String]) -> BTreeMap<String, usize> {
        let mut contagem = BTreeMap::new();
        for chave in chaves {
            if let Some(dono) = self.responsavel(chave) {
                *contagem.entry(dono.to_owned()).or_insert(0) += 1;
            }
        }
        contagem
    }

    fn chaves_que_mudaram(&self, outro: &Anel, chaves: &[String]) -> usize {
        chaves
            .iter()
            .filter(|chave| self.responsavel(chave) != outro.responsavel(chave))
            .count()
    }
}

fn main() {
    let chaves: Vec<String> = (0..1200)
        .map(|i| format!("sku-{i:04}"))
        .collect();

    let mut sem_vnodes = Anel::novo(1);
    for no in ["no-a", "no-b", "no-c"] {
        sem_vnodes.adicionar(no);
    }
    println!(
        "3 nos, 1 vnode cada: {:?}",
        sem_vnodes.distribuicao(&chaves)
    );

    let mut com_vnodes = Anel::novo(100);
    for no in ["no-a", "no-b", "no-c"] {
        com_vnodes.adicionar(no);
    }
    println!(
        "3 nos, 100 vnodes cada: {:?}",
        com_vnodes.distribuicao(&chaves)
    );
    let mesma_chave = chaves
        .iter()
        .all(|chave| com_vnodes.responsavel(chave) == com_vnodes.responsavel(chave));
    println!("mesma chave sempre no mesmo no={mesma_chave}");

    let mut com_no_novo = Anel::novo(100);
    for no in ["no-a", "no-b", "no-c", "no-d"] {
        com_no_novo.adicionar(no);
    }
    let migradas = com_vnodes.chaves_que_mudaram(&com_no_novo, &chaves);
    println!(
        "adicionar no-d: chaves_migradas={} de {} ({:.1}%) distribuicao={:?}",
        migradas,
        chaves.len(),
        100.0 * migradas as f64 / chaves.len() as f64,
        com_no_novo.distribuicao(&chaves)
    );

    let mut sem_no_b = com_no_novo.clone();
    sem_no_b.remover("no-b");
    let migradas_remocao = com_no_novo.chaves_que_mudaram(&sem_no_b, &chaves);
    println!(
        "remover no-b: chaves_migradas={} de {} ({:.1}%)",
        migradas_remocao,
        chaves.len(),
        100.0 * migradas_remocao as f64 / chaves.len() as f64
    );
    println!(
        "distribuicao apos remover no-b: {:?}",
        sem_no_b.distribuicao(&chaves)
    );
}
