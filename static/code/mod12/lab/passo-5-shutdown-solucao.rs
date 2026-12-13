use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, watch, Mutex, Notify};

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

    // Capacidade 8: a main termina de enviar antes do sinal, sem bloquear no
    // `send` enquanto o worker espera a confirmação de parada.
    // watch: a main publica "pare"; o worker observa o último valor.
    let (tx_parada, rx_parada) = watch::channel(false);
    let processados = Arc::new(AtomicUsize::new(0));
    let tres_processados = Arc::new(Notify::new());

    let worker = {
        let receptor = Arc::clone(&receptor);
        let processados = Arc::clone(&processados);
        let tres_processados = Arc::clone(&tres_processados);
        let mut rx_parada = rx_parada.clone();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    // `biased` dá prioridade ao sinal de parada.
                    biased;
                    _ = rx_parada.changed() => {
                        println!("parada: sinal recebido");
                        break;
                    }
                    item = async {
                        let mut rx = receptor.lock().await;
                        rx.recv().await
                    } => match item {
                        Some(bruto) if validar(&bruto) => {
                            let total = processados.fetch_add(1, Ordering::Relaxed) + 1;
                            if total == 3 {
                                // Checkpoint determinístico: avisa a main e espera a
                                // decisão dela antes de puxar o próximo item.
                                tres_processados.notify_one();
                                let _ = rx_parada.changed().await;
                                println!("parada: sinal recebido");
                                break;
                            }
                        }
                        Some(_) => {}
                        None => break,
                    },
                }
            }
        })
    };

    for bruto in brutos() {
        tx.send(bruto).await.unwrap();
    }

    // A main espera o marco e só então pede a parada. O worker termina o
    // item atual e descarta o que ainda está na fila (decisão explícita).
    tres_processados.notified().await;
    tx_parada.send(true).unwrap();

    worker.await.unwrap();
    drop(tx);

    println!("processados: {}", processados.load(Ordering::Relaxed));
}
