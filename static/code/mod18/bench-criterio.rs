use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn mapa_e_soma(valores: &[u64]) -> u64 {
    valores
        .iter()
        .map(|v| v.wrapping_mul(31).wrapping_add(7))
        .sum()
}

fn gerar_valores(quantidade: usize) -> Vec<u64> {
    (0..quantidade as u64)
        .map(|i| i.wrapping_mul(6364136223846793005))
        .collect()
}

fn bench_processamento(c: &mut Criterion) {
    let valores = gerar_valores(1_000);
    c.bench_function("processar_1000", |b| {
        b.iter(|| black_box(mapa_e_soma(black_box(&valores))))
    });
}

criterion_group!(benches, bench_processamento);
criterion_main!(benches);
