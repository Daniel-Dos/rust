use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErroValidacao {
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

#[derive(Debug)]
struct NovoProduto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl NovoProduto {
    fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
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

    fn em_produto(self) -> Result<Produto, Vec<ErroValidacao>> {
        self.validar()?;
        Ok(Produto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        })
    }
}

// TODO: renomeie os campos para camelCase, aceite o alias legado
// `preco_centavos` e rejeite campos desconhecidos.
#[derive(Debug, Deserialize)]
struct NovoProdutoDto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl NovoProdutoDto {
    fn para_dominio(self) -> Result<Produto, Vec<ErroValidacao>> {
        NovoProduto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        }
        .em_produto()
    }
}

// TODO: serialize a resposta em camelCase.
#[derive(Debug, Serialize)]
struct ProdutoResposta {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl From<Produto> for ProdutoResposta {
    fn from(produto: Produto) -> Self {
        Self {
            sku: produto.sku,
            nome: produto.nome,
            preco_centavos: produto.preco_centavos,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let entradas = [
        r#"{"sku":"SKU-001","nome":"Camiseta","precoCentavos":4990}"#,
        r#"{"sku":"SKU-002","nome":"Caneca","preco_centavos":2590}"#,
        r#"{"sku":"SKU-003","nome":"Caderno","preco_centavos":1890,"cor":"azul"}"#,
        r#"{"sku":" ","nome":" ","preco_centavos":0}"#,
    ];

    for entrada in entradas {
        match serde_json::from_str::<NovoProdutoDto>(entrada) {
            Ok(dto) => match dto.para_dominio() {
                Ok(produto) => {
                    let resposta = ProdutoResposta::from(produto);
                    println!("ok: {}", serde_json::to_string(&resposta)?);
                }
                Err(erros) => {
                    let mensagens: Vec<String> =
                        erros.iter().map(ToString::to_string).collect();
                    println!("inválido: {}", mensagens.join("; "));
                }
            },
            Err(erro) => println!("json inválido: {erro}"),
        }
    }
    Ok(())
}
