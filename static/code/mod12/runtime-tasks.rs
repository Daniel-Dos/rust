use std::time::Duration;

async fn trabalho(nome: &'static str, ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    format!("{nome} concluído")
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Uma thread só: as tasks concorrem, mas não rodam em paralelo.
    let a = tokio::spawn(trabalho("a", 50));
    let b = tokio::spawn(trabalho("b", 5));
    println!("current_thread: {} | {}", a.await.unwrap(), b.await.unwrap());

    // JoinSet: tasks criadas em laço; join_next devolve na ordem de conclusão.
    let mut set = tokio::task::JoinSet::new();
    for (nome, ms) in [("lenta", 50), ("rapida", 5)] {
        set.spawn(trabalho(nome, ms));
    }
    while let Some(resultado) = set.join_next().await {
        println!("joinset: {}", resultado.unwrap());
    }

    // CPU/bloqueio: fora do worker async, na pool de bloqueio do runtime.
    let soma = tokio::task::spawn_blocking(|| (1..=100).sum::<u64>())
        .await
        .unwrap();
    println!("spawn_blocking: {soma}");
}
