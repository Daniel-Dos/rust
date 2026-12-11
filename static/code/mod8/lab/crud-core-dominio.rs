// crates/crud-core/src/dominio.rs

#[derive(Debug, Clone, PartialEq)]
pub struct Produto {
    pub id: u32,
    pub nome: String,
    pub preco: f64,
}

impl Produto {
    pub fn novo(id: u32, nome: &str, preco: f64) -> Result<Self, String> {
        if nome.trim().is_empty() {
            return Err("nome vazio".to_string());
        }
        if preco <= 0.0 {
            return Err("preço deve ser positivo".to_string());
        }
        Ok(Produto {
            id,
            nome: nome.trim().to_string(),
            preco,
        })
    }
}
