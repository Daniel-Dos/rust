use std::fs::File;
use std::hint::black_box;

#[inline(never)]
fn trabalho(n: u64) -> u64 {
    (0..n).fold(0u64, |acc, i| {
        acc.wrapping_add(i.wrapping_mul(2_654_435_761))
    })
}

fn main() {
    let guard = pprof::ProfilerGuard::new(100).expect("profiler");
    let total = trabalho(black_box(5_000_000));
    println!("checksum={total}");
    if let Ok(report) = guard.report().build() {
        let arquivo = File::create("flamegraph.svg").expect("criar svg");
        report.flamegraph(arquivo).expect("gerar flamegraph");
        println!("flamegraph.svg gerado");
    }
}
