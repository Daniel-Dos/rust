// `Serialize` e `Deserialize` são proc-macros: o derive gera o código de
// conversão a partir da definição da struct, em tempo de compilação.
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Produto {
    sku: String,
    quantidade: u32,
}

fn main() {
    let produto = Produto {
        sku: "SKU-001".to_owned(),
        quantidade: 3,
    };

    let json = serde_json::to_string(&produto).unwrap();
    println!("json: {json}");

    let de_volta: Produto = serde_json::from_str(&json).unwrap();
    println!("de volta: {:?}", de_volta);
}
