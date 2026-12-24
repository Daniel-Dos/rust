use std::time::Duration;
use tokio::runtime::Builder;

fn main() {
    let runtime = Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime");

    runtime.block_on(async {
        let metrics = tokio::runtime::Handle::current().metrics();
        println!("workers={}", metrics.num_workers());

        let mut tarefas = Vec::new();
        for _ in 0..8 {
            tarefas.push(tokio::spawn(async {
                tokio::time::sleep(Duration::from_millis(10)).await;
                1u64
            }));
        }
        println!("tarefas_vivas_durante={}", metrics.num_alive_tasks() > 0);

        let mut total = 0u64;
        for tarefa in tarefas {
            total += tarefa.await.unwrap();
        }
        println!("total={total}");
    });
}
