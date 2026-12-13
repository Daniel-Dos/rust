use std::time::Duration;

fn main() {
    // Runtime construído na mão: útil em main síncrona, testes e binários
    // que só ligam o Tokio em parte do programa.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let valor = runtime.block_on(async {
        tokio::time::sleep(Duration::from_millis(5)).await;
        "pronto"
    });

    println!("runtime manual: {valor}");
}
