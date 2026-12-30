//! Tempo pausado no Tokio para testar timeout e retry sem esperar de verdade.
//!
//! `start_paused = true` congela o relogio do runtime e o avanca sozinho
//! quando todas as tasks estao esperando por um timer.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::time::{Instant, sleep, timeout};

async fn operacao_instavel(numero: usize, falhas: usize) -> Result<&'static str, &'static str> {
    sleep(Duration::from_millis(10)).await;
    if numero <= falhas {
        Err("indisponivel")
    } else {
        Ok("ok")
    }
}

async fn buscar_com_retry(
    falhas: usize,
    max_tentativas: usize,
) -> (Result<&'static str, &'static str>, usize) {
    let contador = AtomicUsize::new(0);
    for tentativa in 1..=max_tentativas {
        let numero = contador.fetch_add(1, Ordering::SeqCst) + 1;
        let chamada = operacao_instavel(numero, falhas);
        if let Ok(Ok(valor)) = timeout(Duration::from_millis(100), chamada).await {
            return (Ok(valor), contador.load(Ordering::SeqCst));
        }
        if tentativa < max_tentativas {
            let espera = 50u64 * (1u64 << (tentativa - 1));
            sleep(Duration::from_millis(espera)).await;
        }
    }
    (
        Err("tentativas esgotadas"),
        contador.load(Ordering::SeqCst),
    )
}

#[tokio::test(start_paused = true)]
async fn retry_vence_na_terceira_tentativa_sem_espera_real() {
    let inicio = Instant::now();
    let (resultado, tentativas) = buscar_com_retry(2, 4).await;

    assert_eq!(resultado, Ok("ok"));
    assert_eq!(tentativas, 3);

    // Tres chamadas de 10 ms mais os backoffs de 50 ms e 100 ms.
    assert_eq!(inicio.elapsed(), Duration::from_millis(180));
}

#[tokio::test(start_paused = true)]
async fn timeout_estoura_no_tempo_simulado() {
    let inicio = Instant::now();
    let resultado = timeout(Duration::from_millis(250), sleep(Duration::from_secs(30))).await;

    assert!(resultado.is_err());
    assert_eq!(inicio.elapsed(), Duration::from_millis(250));
}

#[tokio::test(start_paused = true)]
async fn retry_desiste_depois_do_limite() {
    let (resultado, tentativas) = buscar_com_retry(99, 3).await;

    assert_eq!(resultado, Err("tentativas esgotadas"));
    assert_eq!(tentativas, 3);
}
