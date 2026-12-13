use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch, Notify, Semaphore};

#[tokio::main]
async fn main() {
    // mpsc limitado: send().await espera quando a fila enche.
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let produtor = tokio::spawn(async move {
        for i in 1..=3 {
            tx.send(i).await.unwrap();
        }
    });
    let mut recebidos = Vec::new();
    while let Some(valor) = rx.recv().await {
        recebidos.push(valor);
    }
    produtor.await.unwrap();
    println!("mpsc: {recebidos:?}");

    // watch: guarda o último valor; quem chega depois lê o estado atual.
    let (tx_estado, mut rx_estado) = watch::channel("iniciando");
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(5)).await;
        tx_estado.send("pronto").unwrap();
    });
    rx_estado.changed().await.unwrap();
    println!("watch: {}", *rx_estado.borrow());

    // Notify: sinal pontual, sem valor, para "acorde".
    let sinal = Arc::new(Notify::new());
    let sinal_worker = Arc::clone(&sinal);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(5)).await;
        sinal_worker.notify_one();
    });
    sinal.notified().await;
    println!("notify: sinal recebido");

    // Semaphore: no máximo 2 tasks usando o recurso ao mesmo tempo.
    let sem = Arc::new(Semaphore::new(2));
    let mut tasks = Vec::new();
    for i in 1..=3 {
        let sem = Arc::clone(&sem);
        tasks.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            tokio::time::sleep(Duration::from_millis(5)).await;
            i
        }));
    }
    let mut soma = 0;
    for task in tasks {
        soma += task.await.unwrap();
    }
    println!("semaphore: soma {soma}, vagas {}", sem.available_permits());
}
