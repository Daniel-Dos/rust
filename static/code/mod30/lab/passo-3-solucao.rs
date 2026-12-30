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

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("runtime com tempo pausado");

    runtime.block_on(async {
        println!("passo 3: tempo pausado e resiliencia");

        let inicio = Instant::now();
        let (resultado, tentativas) = buscar_com_retry(2, 4).await;
        let tempo = inicio.elapsed().as_millis();
        println!(
            "retry: tentativas={} resultado={}",
            tentativas,
            resultado.expect("deveria vencer")
        );
        println!("tempo simulado={}ms", tempo);

        let inicio_timeout = Instant::now();
        let estourou =
            timeout(Duration::from_millis(250), sleep(Duration::from_secs(30))).await;
        let tempo_timeout = inicio_timeout.elapsed().as_millis();
        assert!(estourou.is_err());
        println!("timeout: estourou em {}ms", tempo_timeout);
    });
}
