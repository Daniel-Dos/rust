use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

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

fn validar(bruto: &Bruto) -> bool {
    bruto.quantidade > 0
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel::<Bruto>(2);
    // `Receiver` não clona: os workers dividem um `Mutex` do Tokio.
    let receptor = Arc::new(Mutex::new(rx));

    let mut workers = Vec::new();
    for _ in 0..2 {
        let receptor = Arc::clone(&receptor);
        workers.push(tokio::spawn(async move {
            let mut validos = Vec::new();
            let mut rejeitados = 0;

            loop {
                // Lock só para tirar o próximo item; o guard cai no fim do bloco.
                let item = {
                    let mut rx = receptor.lock().await;
                    rx.recv().await
                };

                match item {
                    Some(bruto) if validar(&bruto) => validos.push(bruto.sku),
                    Some(_) => rejeitados += 1,
                    None => break, // todos os Sender caíram: fim da fila
                }
            }

            (validos, rejeitados)
        }));
    }

    for bruto in brutos() {
        tx.send(bruto).await.unwrap();
    }
    drop(tx); // fecha a fila: os workers saem do recv com None

    let mut validos = Vec::new();
    let mut rejeitados = 0;
    for worker in workers {
        let (mut v, r) = worker.await.unwrap();
        validos.append(&mut v);
        rejeitados += r;
    }
    validos.sort_unstable(); // ordem de chegada não é determinística

    println!("validos: {validos:?}");
    println!("rejeitados: {rejeitados}");
}
