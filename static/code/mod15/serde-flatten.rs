use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NovoProdutoDto {
    sku: String,
    nome: String,
    // Aceita também o nome legado `preco_centavos`.
    #[serde(alias = "preco_centavos")]
    preco_centavos: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    estoque: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Pagina<T> {
    itens: Vec<T>,
    total: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct RespostaProdutos {
    #[serde(flatten)]
    pagina: Pagina<NovoProdutoDto>,
    #[serde(rename = "proximaPagina", skip_serializing_if = "Option::is_none")]
    proxima_pagina: Option<String>,
}

fn main() {
    let entrada = r#"{
        "sku": "SKU-001",
        "nome": "Camiseta",
        "preco_centavos": 4990,
        "estoque": 10
    }"#;
    let dto: NovoProdutoDto = serde_json::from_str(entrada).unwrap();
    println!("{dto:?}");
    println!("{}", serde_json::to_string(&dto).unwrap());

    let resposta = RespostaProdutos {
        pagina: Pagina {
            itens: vec![dto],
            total: 1,
        },
        proxima_pagina: None,
    };
    println!("{}", serde_json::to_string(&resposta).unwrap());

    let com_extra =
        r#"{"sku":"SKU-002","nome":"Caneca","precoCentavos":2590,"cor":"azul"}"#;
    let erro = serde_json::from_str::<NovoProdutoDto>(com_extra).unwrap_err();
    println!("erro: {erro}");
}
