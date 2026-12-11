// crates/crud-core/src/dominio.rs (final, com testes)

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cria_produto_valido() {
        let p = Produto::novo(1, " Teclado ", 150.0).unwrap();
        assert_eq!(p.nome, "Teclado");
        assert_eq!(p.preco, 150.0);
    }

    #[test]
    fn rejeita_nome_vazio() {
        assert!(Produto::novo(1, "   ", 10.0).is_err());
    }

    #[test]
    fn rejeita_preco_nao_positivo() {
        assert!(Produto::novo(1, "Mouse", 0.0).is_err());
        assert!(Produto::novo(1, "Mouse", -1.0).is_err());
    }
}
