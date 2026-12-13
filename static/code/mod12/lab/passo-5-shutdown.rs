use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

#[derive(Debug, Clone)]
struct Bruto {
    sku: &'static str,
    quantidade: i32,
}

fn brutos() -> Vec<Bruto> {
    vec![
        Bruto { sku: "SKU-001", quantidade: 2 },
        Bruto { sku: "SKU-002", quantidade: 1 },
        Bruto { sku: "SKU-003", quantidade: 0 },
        Bruto { sku: "SKU-004", quantidade: 3 },
        Bruto { sku: "SKU-005", quantidade: 4 },
        Bruto { sku: "SKU-006", quantidade: 5 },
    ]
}

fn validar(bruto: &Bruto) -> bool {
    bruto.quantidade > 0
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel::<Bruto>(8);
    let receptor = Arc::new(Mutex::new(rx));
    let processados = Arc::new(AtomicUsize::new(0));

    // Um worker só para a saída ser determinística; o padrão vale para N.
    // Capacidade 8: a main termina de enviar antes do sinal, sem bloquear.
    let worker = {
        let receptor = Arc::clone(&receptor);
        let processados = Arc::clone(&processados);
        tokio::spawn(async move {
            loop {
                let item = {
                    let mut rx = receptor.lock().await;
                    rx.recv().await
                };

                match item {
                    Some(bruto) if validar(&bruto) => {
                        processados.fetch_add(1, Ordering::Relaxed);
                    }
                    Some(_) => {}
                    None => break,
                }
            }
        })
    };

    for bruto in brutos() {
        tx.send(bruto).await.unwrap();
    }
    drop(tx);
    worker.await.unwrap();

    // TODO: crie um `watch` de parada, pare o worker no `select!` e sinalize
    // depois de 3 itens processados. O que acontece com os itens na fila?
    println!("processados: {}", processados.load(Ordering::Relaxed));
}
