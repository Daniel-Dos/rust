use rayon::prelude::*;
use tokio::runtime::Builder;

fn soma_paralela(valores: &[u64]) -> u64 {
    valores.par_iter().map(|v| v.wrapping_mul(31)).sum()
}

fn main() {
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");

    runtime.block_on(async {
        let valores: Vec<u64> = (0..100_000).collect();
        let total = tokio::task::spawn_blocking(move || soma_paralela(&valores))
            .await
            .expect("task");
        println!("total={total}");
    });
}
