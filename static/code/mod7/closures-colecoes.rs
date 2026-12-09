// Closures aparecem nas APIs de coleções do dia a dia.

use std::collections::HashMap;

fn main() {
    let mut produtos = vec![(1, "Mouse"), (2, "Teclado"), (3, "Monitor")];

    produtos.sort_by_key(|(_, nome)| *nome);
    produtos.retain(|(_, nome)| nome.len() > 5);

    let mut estoque: HashMap<&str, u32> = HashMap::new();
    estoque.entry("mouse").and_modify(|q| *q += 1).or_insert(1);
    estoque.entry("teclado").or_insert_with(|| 5);

    for (id, nome) in produtos.drain(..) {
        println!("{id}: {nome}");
    }

    println!("{estoque:?}");
}
