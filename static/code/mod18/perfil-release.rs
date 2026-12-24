use std::hint::black_box;

#[inline(never)]
fn trabalho(n: u64) -> u64 {
    (0..n).fold(0u64, |acc, i| {
        acc.wrapping_add(i.wrapping_mul(2_654_435_761))
    })
}

fn main() {
    let total = trabalho(black_box(2_000_000));
    println!("debug_assertions={}", cfg!(debug_assertions));
    println!("checksum={total}");
}
