//! Os mesmos cuidados da aula, agora com o Tokio.
//!
//! Dependências: `tokio = { version = "1", features = ["macros", "rt", "time", "test-util"] }`
//! Rode com `cargo test`. O laboratório do `armazem` não depende do Tokio;
//! este snippet existe para comparar o runtime próprio com o do Tokio.

use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn timeout_vence_sem_esperar_tempo_real() {
    let inicio = tokio::time::Instant::now();

    let resultado = tokio::time::timeout(
        Duration::from_millis(50),
        std::future::pending::<()>(),
    )
    .await;

    assert!(resultado.is_err());
    assert_eq!(inicio.elapsed(), Duration::from_millis(50));
}

#[tokio::test(flavor = "current_thread")]
async fn spawn_blocking_nao_trava_o_worker() {
    let (tx, rx) = std::sync::mpsc::channel();

    let bloqueante = tokio::task::spawn_blocking(move || {
        rx.recv().expect("canal fechado")
    });

    // Se `spawn_blocking` rodasse no worker, esta task nunca seria pollada
    // enquanto a closure esperasse e o teste travaria.
    let tarefa = tokio::spawn(async move {
        tx.send(42).expect("receiver sumiu");
    });

    tarefa.await.expect("task falhou");
    assert_eq!(bloqueante.await.expect("spawn_blocking falhou"), 42);
}
