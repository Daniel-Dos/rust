// src/main.rs: o binário é fino e consome a biblioteca pelo nome do pacote.

use crud::{total, Produto};

fn main() {
    let produtos = vec![
        Produto::novo("Teclado", 150.0).unwrap(),
        Produto::novo("Mouse", 80.0).unwrap(),
    ];

    println!("Total: {}", total(&produtos));
}
