use rayon::prelude::*;

const LINHAS: usize = 200_000;

fn hash(i: u64) -> u64 {
    i.wrapping_mul(6364136223846793005)
        .rotate_left(17)
        ^ (i >> 7)
}

fn sequencial() -> (u64, u64) {
    (0..LINHAS as u64)
        .map(hash)
        .fold((0, 0), |(soma, chk), h| {
            (soma.wrapping_add(h % 1000), chk.wrapping_add(h))
        })
}

fn paralelo() -> (u64, u64) {
    (0..LINHAS as u64)
        .into_par_iter()
        .map(hash)
        .map(|h| (h % 1000, h))
        .reduce(
            || (0, 0),
            |(s1, c1), (s2, c2)| (s1.wrapping_add(s2), c1.wrapping_add(c2)),
        )
}

fn main() {
    let seq = sequencial();
    let par = paralelo();
    println!("sequencial={seq:?}");
    println!("paralelo={par:?}");
    println!("iguais={}", seq == par);
}
