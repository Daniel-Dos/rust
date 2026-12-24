#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    let _profiler = dhat::Profiler::new_heap();
    let dados: Vec<String> = (0..1_000).map(|i| format!("SKU-{i:06}")).collect();
    println!("alocacoes geradas: {}", dados.len());
}
