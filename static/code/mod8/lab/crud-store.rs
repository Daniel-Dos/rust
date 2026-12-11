// crates/crud-core/src/store.rs
// Módulo opcional, compilado apenas com a feature "store".

use std::collections::HashMap;

use crate::dominio::Produto;

pub trait Armazenamento {
    fn salvar(&mut self, produto: Produto);
    fn listar(&self) -> Vec<&Produto>;
}

#[derive(Default)]
pub struct Memoria {
    itens: HashMap<u32, Produto>,
}

impl Armazenamento for Memoria {
    fn salvar(&mut self, produto: Produto) {
        self.itens.insert(produto.id, produto);
    }

    fn listar(&self) -> Vec<&Produto> {
        self.itens.values().collect()
    }
}
