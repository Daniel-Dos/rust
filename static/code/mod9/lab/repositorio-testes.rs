// crates/crud-core/src/repositorio.rs (final, com testes)

use std::collections::HashMap;

use crate::dominio::Produto;

#[derive(Debug, PartialEq)]
pub enum ErroRepositorio {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn produto(id: u32) -> Produto {
        Produto::novo(id, "Item", 10.0).unwrap()
    }

    #[test]
    fn inserir_e_buscar() {
        let mut repo = Repositorio::novo();
        repo.inserir(produto(1));
        assert_eq!(repo.buscar(1).unwrap().id, 1);
    }

    #[test]
    fn remover_devolve_o_produto() {
        let mut repo = Repositorio::novo();
        repo.inserir(produto(2));
        assert_eq!(repo.remover(2).unwrap().id, 2);
        assert_eq!(repo.remover(2).unwrap_err(), ErroRepositorio::NaoEncontrado(2));
    }

    #[test]
    fn listar_devolve_todos() {
        let mut repo = Repositorio::novo();
        repo.inserir(produto(1));
        repo.inserir(produto(2));
        assert_eq!(repo.listar().len(), 2);
    }
}
