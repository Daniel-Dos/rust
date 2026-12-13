use tokio::sync::mpsc;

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
    let (tx, mut rx) = mpsc::channel::<Bruto>(2);

    let produtor = tokio::spawn(async move {
        for bruto in brutos() {
            tx.send(bruto).await.unwrap();
        }
    });

    let mut consumidos = 0;
    while let Some(_bruto) = rx.recv().await {
        consumidos += 1;
    }
    produtor.await.unwrap();

    // TODO: suba 2 workers com `tokio::spawn`, cada um com uma cópia do
    // `Arc<tokio::sync::Mutex<Receiver>>`. Crie `validar` (quantidade > 0),
    // acumule `(validos, rejeitados)` em cada worker e junte na main.
    println!("consumidos: {consumidos}");
}
