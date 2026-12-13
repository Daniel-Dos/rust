#[derive(Debug, Clone)]
struct Bruto {
    sku: &'static str,
    quantidade: i32,
}

fn brutos() -> Vec<Bruto> {
    vec![
        Bruto { sku: "SKU-002", quantidade: 1 },
        Bruto { sku: "SKU-001", quantidade: 2 },
        Bruto { sku: "SKU-003", quantidade: 0 },
        Bruto { sku: "SKU-004", quantidade: 3 },
    ]
}

#[tokio::main]
async fn main() {
    let mut consumidos = 0;

    // TODO: troque o laço sequencial por um canal limitado a 2 itens:
    // a main produz e um consumidor lê com `recv().await`.
    for _bruto in brutos() {
        consumidos += 1;
    }

    println!("consumidos: {consumidos}");
}
