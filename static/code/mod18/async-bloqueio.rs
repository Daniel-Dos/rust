use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::join;

fn trabalho_cpu() -> u64 {
    std::thread::sleep(Duration::from_millis(100));
    21 * 2
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // 1. Bloqueio direto dentro do runtime: a outra task espera.
    println!("direto: A inicio");
    let (a, b) = join!(
        async {
            let valor = trabalho_cpu();
            println!("direto: A fim ({valor})");
            valor
        },
        async {
            println!("direto: B rodou");
            1u64
        },
    );
    println!("direto: soma={}", a + b);

    // 2. spawn_blocking tira o trabalho bloqueante do worker.
    println!("spawn_blocking: A inicio");
    let (a, b) = join!(
        async {
            let valor = tokio::task::spawn_blocking(trabalho_cpu).await.unwrap();
            println!("spawn_blocking: A fim ({valor})");
            valor
        },
        async {
            println!("spawn_blocking: B rodou");
            1u64
        },
    );
    println!("spawn_blocking: soma={}", a + b);

    // 3. Mutex std liberado antes do await (o guard nao cruza o await).
    let estado = Arc::new(Mutex::new(0u32));
    {
        let mut guard = estado.lock().unwrap();
        *guard += 1;
    }
    tokio::task::yield_now().await;
    println!("mutex liberado antes do await: {}", estado.lock().unwrap());
}
