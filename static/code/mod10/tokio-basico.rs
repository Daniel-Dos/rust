use std::time::{Duration, Instant};

async fn buscar(nome: &str, ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("{nome} pronto")
}

#[tokio::main]
async fn main() {
    // Criar o future não executa nada: ele só roda quando alguém faz await.
    let futuro = buscar("a", 30);
    drop(futuro);

    let inicio = Instant::now();
    let a = buscar("a", 30).await;
    let b = buscar("b", 30).await;
    println!(
        "sequencial: {a}, {b} em ~{} ms",
        inicio.elapsed().as_millis()
    );

    let inicio = Instant::now();
    let (a, b) = tokio::join!(buscar("a", 30), buscar("b", 30));
    println!("join: {a}, {b} em ~{} ms", inicio.elapsed().as_millis());

    let tarefa = tokio::spawn(async { 21 * 2 });
    println!("spawn: {}", tarefa.await.unwrap());

    match tokio::time::timeout(Duration::from_millis(10), buscar("lenta", 50)).await {
        Ok(valor) => println!("timeout: {valor}"),
        Err(_) => println!("timeout: estourou"),
    }

    tokio::select! {
        valor = buscar("rápida", 5) => println!("select: {valor}"),
        valor = buscar("lenta", 50) => println!("select: {valor}"),
    }

    let soma = tokio::task::spawn_blocking(|| (1..=100).sum::<u64>())
        .await
        .unwrap();
    println!("spawn_blocking: {soma}");
}
