use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
struct Sku(String);

impl fmt::Display for Sku {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug)]
struct SkuInvalido;

impl fmt::Display for SkuInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sku deve ter o formato SKU-NNN")
    }
}

impl std::error::Error for SkuInvalido {}

impl TryFrom<String> for Sku {
    type Error = SkuInvalido;

    fn try_from(valor: String) -> Result<Self, Self::Error> {
        let bytes = valor.as_bytes();
        let formato_ok = bytes.len() == 7
            && valor.starts_with("SKU-")
            && bytes[4..].iter().all(u8::is_ascii_digit);
        if formato_ok {
            Ok(Self(valor))
        } else {
            Err(SkuInvalido)
        }
    }
}

impl From<Sku> for String {
    fn from(sku: Sku) -> Self {
        sku.0
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "NovoProdutoRaw")]
struct NovoProduto {
    sku: Sku,
    nome: String,
    preco_centavos: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NovoProdutoRaw {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

impl TryFrom<NovoProdutoRaw> for NovoProduto {
    type Error = String;

    fn try_from(raw: NovoProdutoRaw) -> Result<Self, Self::Error> {
        let mut erros = Vec::new();
        let sku = match Sku::try_from(raw.sku) {
            Ok(sku) => Some(sku),
            Err(erro) => {
                erros.push(erro.to_string());
                None
            }
        };
        if raw.nome.trim().is_empty() {
            erros.push("nome não pode ser vazio".to_owned());
        }
        if raw.preco_centavos <= 0 {
            erros.push("preço deve ser maior que zero".to_owned());
        }
        match (sku, erros.is_empty()) {
            (Some(sku), true) => Ok(Self {
                sku,
                nome: raw.nome,
                preco_centavos: raw.preco_centavos,
            }),
            _ => Err(erros.join("; ")),
        }
    }
}

fn main() {
    let valido = r#"{"sku":"SKU-123","nome":"Camiseta","precoCentavos":4990}"#;
    match serde_json::from_str::<NovoProduto>(valido) {
        Ok(produto) => {
            println!(
                "ok: {} | {} | {}",
                produto.sku, produto.nome, produto.preco_centavos
            );
            let json = serde_json::to_string(&produto).unwrap();
            println!("json: {json}");
        }
        Err(erro) => println!("erro: {erro}"),
    }

    let invalido = r#"{"sku":"sku-1","nome":" ","precoCentavos":0}"#;
    match serde_json::from_str::<NovoProduto>(invalido) {
        Ok(_) => println!("aceitou inválido"),
        Err(erro) => println!("erro: {erro}"),
    }
}
