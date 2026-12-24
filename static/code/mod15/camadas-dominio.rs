//! Núcleo de domínio: não importa `axum`, `sqlx` nem `serde`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroValidacao {
    SkuVazio,
    NomeVazio,
    PrecoInvalido,
}

impl fmt::Display for ErroValidacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkuVazio => write!(f, "sku não pode ser vazio"),
            Self::NomeVazio => write!(f, "nome não pode ser vazio"),
            Self::PrecoInvalido => write!(f, "preço deve ser maior que zero"),
        }
    }
}

impl std::error::Error for ErroValidacao {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NovoProduto {
    pub sku: String,
    pub nome: String,
    pub preco_centavos: i64,
}

impl NovoProduto {
    pub fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        let mut erros = Vec::new();
        if self.sku.trim().is_empty() {
            erros.push(ErroValidacao::SkuVazio);
        }
        if self.nome.trim().is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }
        if erros.is_empty() { Ok(()) } else { Err(erros) }
    }

    pub fn em_produto(self) -> Result<Produto, Vec<ErroValidacao>> {
        self.validar()?;
        Ok(Produto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        })
    }
}

fn main() {
    let valido = NovoProduto {
        sku: "SKU-001".to_owned(),
        nome: "Camiseta".to_owned(),
        preco_centavos: 4990,
    };
    match valido.em_produto() {
        Ok(produto) => println!(
            "produto: {} | {} | {} centavos",
            produto.sku, produto.nome, produto.preco_centavos
        ),
        Err(erros) => println!("inválido: {erros:?}"),
    }

    let invalido = NovoProduto {
        sku: "  ".to_owned(),
        nome: "Caneca".to_owned(),
        preco_centavos: 0,
    };
    match invalido.em_produto() {
        Ok(_) => println!("produto criado"),
        Err(erros) => {
            println!("erros: {}", erros.len());
            for erro in erros {
                println!("- {erro}");
            }
        }
    }
}
