use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Mensagem<T> {
    id: String,
    correlation_id: String,
    tipo: String,
    payload: T,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "comando", rename_all = "snake_case")]
enum ComandoImportacao {
    CriarProduto {
        sku: String,
        nome: String,
        preco_centavos: i64,
    },
}

fn main() {
    let mensagem = Mensagem {
        id: "importacao-001".to_owned(),
        correlation_id: "req-2026-001".to_owned(),
        tipo: "importacao.criada".to_owned(),
        payload: ComandoImportacao::CriarProduto {
            sku: "SKU-010".to_owned(),
            nome: "Boné".to_owned(),
            preco_centavos: 3590,
        },
    };

    let json = serde_json::to_string(&mensagem).expect("serializar");
    println!("json: {json}");

    let lida: Mensagem<ComandoImportacao> =
        serde_json::from_str(&json).expect("desserializar");
    match &lida.payload {
        ComandoImportacao::CriarProduto {
            sku,
            preco_centavos,
            ..
        } => println!(
            "comando: criar_produto sku={sku} preco={preco_centavos} correlation={}",
            lida.correlation_id
        ),
    }
}
