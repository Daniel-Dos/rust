// src/lib.rs: a biblioteca concentra as regras de negócio.

#[derive(Debug, Clone)]
pub struct Produto {
    pub nome: String,
    pub preco: f64,
}

impl Produto {
    pub fn novo(nome: &str, preco: f64) -> Option<Self> {
        (preco > 0.0).then(|| Produto {
            nome: nome.to_string(),
            preco,
        })
    }
}

pub fn total(produtos: &[Produto]) -> f64 {
    produtos.iter().map(|p| p.preco).sum()
}
