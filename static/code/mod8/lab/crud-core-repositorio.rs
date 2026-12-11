// crates/crud-core/src/repositorio.rs

use std::collections::HashMap;

use crate::dominio::Produto;

#[derive(Debug, thiserror::Error)]
pub enum ErroRepositorio {
    #[error("produto {0} não encontrado")]
    NaoEncontrado(u32),
}

pub struct Repositorio {
    itens: HashMap<u32, Produto>,
}

impl Repositorio {
    pub fn novo() -> Self {
        Repositorio {
            itens: HashMap::new(),
        }
    }

    pub fn inserir(&mut self, produto: Produto) {
        self.itens.insert(produto.id, produto);
    }

    pub fn buscar(&self, id: u32) -> Result<&Produto, ErroRepositorio> {
        self.itens.get(&id).ok_or(ErroRepositorio::NaoEncontrado(id))
    }

    pub fn remover(&mut self, id: u32) -> Result<Produto, ErroRepositorio> {
        self.itens
            .remove(&id)
            .ok_or(ErroRepositorio::NaoEncontrado(id))
    }

    pub fn listar(&self) -> Vec<&Produto> {
        self.itens.values().collect()
    }
}
