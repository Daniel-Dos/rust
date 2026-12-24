use std::str::FromStr;

use serde::Deserialize;

const MAX_NOME: usize = 80;
const MAX_SKU: usize = 32;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProdutoNovoDto {
    sku: String,
    nome: String,
    preco_centavos: i64,
    estoque: i32,
}

#[derive(Debug)]
struct ErroEntrada(Vec<String>);

/// Whitelist de ordenação: o valor externo nunca vira SQL.
#[derive(Debug, Clone, Copy)]
enum Ordenacao {
    Nome,
    Preco,
    Estoque,
}

impl Ordenacao {
    fn sql(self) -> &'static str {
        match self {
            Ordenacao::Nome => "nome ASC",
            Ordenacao::Preco => "preco_centavos ASC",
            Ordenacao::Estoque => "estoque DESC",
        }
    }
}

impl FromStr for Ordenacao {
    type Err = String;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor {
            "nome" => Ok(Self::Nome),
            "preco" => Ok(Self::Preco),
            "estoque" => Ok(Self::Estoque),
            outro => Err(format!("ordenacao invalida: {outro:?}")),
        }
    }
}

fn validar(dto: &ProdutoNovoDto) -> Result<(), ErroEntrada> {
    let mut erros = Vec::new();

    if dto.sku.trim().is_empty() || dto.sku.len() > MAX_SKU {
        erros.push(format!("sku deve ter entre 1 e {MAX_SKU} caracteres"));
    }
    if dto.sku.chars().any(|c| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')) {
        erros.push("sku aceita apenas A-Z, 0-9 e hifen".to_owned());
    }
    if dto.nome.trim().is_empty() {
        erros.push("nome nao pode ser vazio".to_owned());
    }
    if dto.nome.chars().count() > MAX_NOME {
        erros.push(format!("nome excede {MAX_NOME} caracteres"));
    }
    if dto.preco_centavos <= 0 {
        erros.push("preco deve ser maior que zero".to_owned());
    }
    if dto.estoque < 0 {
        erros.push("estoque nao pode ser negativo".to_owned());
    }

    if erros.is_empty() {
        Ok(())
    } else {
        Err(ErroEntrada(erros))
    }
}

/// `ordem.sql()` só devolve fragmentos fixos; valores continuam em binds.
fn consulta(ordem: Ordenacao) -> String {
    format!(
        "SELECT sku, nome FROM produtos ORDER BY {} LIMIT $1 OFFSET $2",
        ordem.sql()
    )
}

fn main() {
    let valido: ProdutoNovoDto = serde_json::from_str(
        r#"{"sku":"SKU-100","nome":"Teclado","precoCentavos":12990,"estoque":12}"#,
    )
    .expect("json valido");

    validar(&valido).expect("produto valido");
    println!(
        "produto valido: {} | {} | {} centavos | estoque {}",
        valido.sku, valido.nome, valido.preco_centavos, valido.estoque
    );

    let invalido = ProdutoNovoDto {
        sku: "sku invalido!".to_owned(),
        nome: "x".repeat(81),
        preco_centavos: 0,
        estoque: -1,
    };
    let erros = validar(&invalido).expect_err("produto invalido");
    println!("erros: {}", erros.0.len());
    for erro in &erros.0 {
        println!("- {erro}");
    }

    let ordem = "preco; DROP TABLE produtos".parse::<Ordenacao>();
    println!(
        "ordenacao rejeitada: {}",
        ordem.expect_err("texto fora da whitelist")
    );

    println!("consulta: {}", consulta(Ordenacao::Preco));
}
