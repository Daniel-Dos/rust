// HashSet garante unicidade e operações de conjunto.

use std::collections::HashSet;

fn main() {
    let mut tags: HashSet<&str> = HashSet::new();
    tags.insert("rust");
    tags.insert("cli");
    tags.insert("rust");

    println!("tags: {} itens", tags.len());
    println!("tem cli? {}", tags.contains("cli"));

    let mut permitidas: HashSet<&str> = HashSet::new();
    permitidas.insert("rust");
    permitidas.insert("web");
    permitidas.insert("cli");

    println!("interseção: {:?}", tags.intersection(&permitidas));
    println!("diferença: {:?}", permitidas.difference(&tags));
}
