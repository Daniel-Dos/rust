use std::hint::black_box;

#[inline(never)]
fn gerar(quantidade: usize) -> Vec<u64> {
    (0..quantidade as u64)
        .map(|i| {
            i.wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407)
        })
        .collect()
}

#[inline(never)]
fn normalizar(valores: &mut [u64]) {
    for v in valores {
        *v = (*v % 10_000).wrapping_add(1);
    }
}

#[inline(never)]
fn agregar(valores: &[u64]) -> (u64, u64) {
    let soma = valores.iter().copied().sum::<u64>();
    let checksum = valores
        .iter()
        .fold(0u64, |acc, v| acc.wrapping_mul(1_099_511_628_211) ^ v);
    (soma, checksum)
}

fn main() {
    let base = gerar(20_000);
    let mut ultimo = (0u64, 0u64);
    for _ in 0..500 {
        let mut dados = base.clone();
        normalizar(&mut dados);
        ultimo = agregar(black_box(&dados));
    }
    println!(
        "registros={} soma={} checksum={}",
        base.len(),
        ultimo.0,
        ultimo.1
    );
}
