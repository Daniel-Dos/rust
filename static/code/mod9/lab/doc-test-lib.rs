// crates/crud-core/src/lib.rs (trecho com doc test)

use std::collections::HashMap;

pub mod dominio;
pub mod repositorio;

pub use dominio::Produto;
pub use repositorio::{ErroRepositorio, Repositorio};

/// Calcula o total de uma lista de produtos.
///
/// ```
/// use crud_core::Produto;
/// use crud_core::total;
///
/// let itens = vec![
///     Produto::novo(1, "Teclado", 150.0).unwrap(),
///     Produto::novo(2, "Mouse", 80.0).unwrap(),
/// ];
/// assert_eq!(total(&itens), 230.0);
/// ```
pub fn total(produtos: &[Produto]) -> f64 {
    produtos.iter().map(|p| p.preco).sum()
}

/// Um estoque simples em memória para o exercício.
///
/// Este tipo é auxiliar do laboratório; não confunda com o trait
/// `Armazenamento` do Módulo 08.
///
/// ```
/// use crud_core::Estoque;
///
/// let mut estoque = Estoque::novo();
/// estoque.inserir("chave", 1);
/// assert_eq!(estoque.buscar("chave"), Some(&1));
/// ```
pub struct Estoque {
    itens: HashMap<String, i32>,
}

impl Estoque {
    pub fn novo() -> Self {
        Estoque {
            itens: HashMap::new(),
        }
    }

    pub fn inserir(&mut self, chave: &str, valor: i32) {
        self.itens.insert(chave.to_string(), valor);
    }

    pub fn buscar(&self, chave: &str) -> Option<&i32> {
        self.itens.get(chave)
    }
}
