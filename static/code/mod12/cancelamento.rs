use std::time::Duration;

async fn contar() -> u32 {
    let mut total = 0;
    for _ in 0..5 {
        tokio::time::sleep(Duration::from_millis(10)).await;
        total += 1;
    }
    total
}

#[tokio::main]
async fn main() {
    // abort(): a task é interrompida no próximo ponto de suspensão.
    let tarefa = tokio::spawn(contar());
    tokio::time::sleep(Duration::from_millis(12)).await;
    tarefa.abort();
    match tarefa.await {
        Ok(total) => println!("abort: terminou com {total}"),
        Err(erro) if erro.is_cancelled() => println!("abort: cancelada"),
        Err(erro) => println!("abort: falhou: {erro}"),
    }

    // select!: o primeiro branch vence e o outro future é dropado (cancelado).
    let vencedor = tokio::select! {
        total = contar() => format!("contar terminou com {total}"),
        _ = tokio::time::sleep(Duration::from_millis(30)) => "timer venceu".to_owned(),
    };
    println!("select: {vencedor}");
}
