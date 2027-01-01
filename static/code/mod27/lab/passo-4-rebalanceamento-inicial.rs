// TODO: implemente consistent hashing e plano de migração do Módulo 09.
//
// Tarefas:
// 1. Reuse o passo 3 via `#[path]` para manter os testes anteriores.
// 2. Implemente o hash FNV-1a com mistura (splitmix) e o Anel com
//    `replicas`, `pontos` ordenados e conjunto de nós.
// 3. `adicionar` insere `replicas` pontos virtuais `"{no}#{i}"`; não duplica
//    nó já presente. `remover` apaga todos os pontos do nó.
// 4. `responsavel` procura o primeiro ponto >= hash da chave e dá a volta no
//    anel se necessário.
// 5. `planejar_rebalanceamento` devolve as chaves cujo dono mudou, ordenadas,
//    com `de` e `para`.
// 6. Teste estabilidade da chave, equilíbrio com 1 versus 100 vnodes,
//    adição/remoção de nó, plano ordenado e determinístico, anel vazio e nó
//    repetido.

#![allow(dead_code, unused_variables)]

#[path = "passo-3-snapshot-recuperacao-inicial.rs"]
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

impl Anel {
    pub fn novo(replicas: usize) -> Self {
        todo!("criar anel vazio com quantidade de réplicas virtuais")
    }

    pub fn adicionar(&mut self, no: &str) {
        todo!("inserir pontos virtuais do nó sem duplicar")
    }

    pub fn remover(&mut self, no: &str) {
        todo!("remover todos os pontos do nó")
    }

    pub fn nos(&self) -> &BTreeSet<String> {
        todo!("conjunto de nós do anel")
    }

    pub fn responsavel(&self, chave: &str) -> Option<&str> {
        todo!("buscar o primeiro ponto >= hash da chave com wrap")
    }

    pub fn distribuicao(&self, chaves: &[String]) -> BTreeMap<String, usize> {
        todo!("contar chaves por responsável")
    }
}

pub fn planejar_rebalanceamento(
    antes: &Anel,
    depois: &Anel,
    chaves: &[String],
) -> Vec<Migracao> {
    todo!("listar chaves cujo dono mudou, ordenadas por chave")
}
