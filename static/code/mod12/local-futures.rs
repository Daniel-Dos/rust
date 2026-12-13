use std::rc::Rc;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // LocalSet permite rodar futures !Send na thread atual.
    let local = tokio::task::LocalSet::new();

    local
        .run_until(async {
            let saldo = Rc::new(100);
            let saldo_task = Rc::clone(&saldo);

            tokio::task::spawn_local(async move {
                println!("task local: {}", *saldo_task + 10);
            })
            .await
            .unwrap();

            // O Rc continua válido depois da task, pois nada cruzou threads.
            println!("original: {saldo}");
        })
        .await;
}
