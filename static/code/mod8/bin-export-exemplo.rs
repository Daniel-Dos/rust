// src/bin/export.rs: um segundo binário do mesmo pacote.
// Rode com `cargo run --bin export`.

use crud::{total, Produto};

fn main() {
    let produtos = vec![Produto::novo("Monitor", 900.0).unwrap()];
    println!("Exportando relatório com total {}", total(&produtos));
}
