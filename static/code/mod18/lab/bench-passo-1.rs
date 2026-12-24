#[allow(dead_code)]
#[path = "../src/bin/passo-1.rs"]
mod passo;

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn bench_importacao(c: &mut Criterion) {
    let linhas = passo::gerar_linhas(passo::SEED, passo::REGISTROS);
    c.bench_function("importar_catalogo_5000", |b| {
        b.iter(|| black_box(passo::importar(black_box(&linhas))))
    });
}

criterion_group!(benches, bench_importacao);
criterion_main!(benches);
