use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NovoItem {
    nome: String,
    preco_centavos: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    descricao: Option<String>,
}

#[derive(Debug, Serialize)]
struct ProblemDetails {
    #[serde(rename = "type")]
    tipo: String,
    title: String,
    status: u16,
    detail: String,
}

fn main() {
    let entrada = r#"{"nome":"Caneta","precoCentavos":250}"#;
    let item: NovoItem = serde_json::from_str(entrada).unwrap();
    println!("{item:?}");
    println!("{}", serde_json::to_string(&item).unwrap());

    let problema = ProblemDetails {
        tipo: "https://lets-rust.dev/problems/422".to_owned(),
        title: "Validação falhou".to_owned(),
        status: 422,
        detail: "nome não pode ser vazio".to_owned(),
    };
    println!("{}", serde_json::to_string_pretty(&problema).unwrap());

    let erro =
        serde_json::from_str::<NovoItem>(r#"{"nome":"X","preco_centavos":1}"#).unwrap_err();
    println!("campo desconhecido: {erro}");
}
