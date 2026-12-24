use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Notify, mpsc};
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
struct Entrega {
    id: String,
}

async fn processar(entrega: &Entrega) -> anyhow::Result<()> {
    // Simula o efeito no banco ou chamada externa.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let _ = entrega;
    Ok(())
}

async fn worker(
    mut fila: mpsc::Receiver<Entrega>,
    token: CancellationToken,
    inicio: Arc<Notify>,
) -> anyhow::Result<()> {
    let mut processadas = 0;

    loop {
        tokio::select! {
            biased;
            // Parada cooperativa: deixa de puxar novas mensagens.
            _ = token.cancelled() => break,
            entrega = fila.recv() => {
                let Some(entrega) = entrega else { break };
                println!("processando: {}", entrega.id);
                inicio.notify_one();
                // Drena a mensagem em voo com limite de tempo.
                match tokio::time::timeout(Duration::from_secs(5), processar(&entrega)).await {
                    Ok(resultado) => {
                        resultado?;
                        println!("ack: {}", entrega.id);
                        processadas += 1;
                    }
                    Err(_) => println!("timeout: {}", entrega.id),
                }
            }
        }
    }

    let mut restantes = 0;
    while fila.try_recv().is_ok() {
        restantes += 1;
    }
    println!("worker encerrado: processadas={processadas} restantes={restantes}");
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, rx) = mpsc::channel(4);
    tx.send(Entrega { id: "importacao-001".to_owned() }).await?;
    tx.send(Entrega { id: "importacao-002".to_owned() }).await?;
    println!("inicio: 2 mensagens na fila");

    let token = CancellationToken::new();
    let inicio = Arc::new(Notify::new());
    let worker_task = tokio::spawn(worker(rx, token.clone(), inicio.clone()));

    inicio.notified().await;
    println!("sinal de parada recebido");
    token.cancel();

    worker_task.await??;
    // No `axum`, o mesmo token alimenta `with_graceful_shutdown`:
    // axum::serve(listener, app).with_graceful_shutdown(token.cancelled()).await?;
    Ok(())
}
