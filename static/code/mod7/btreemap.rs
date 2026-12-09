// BTreeMap mantém as chaves ordenadas e permite ranges.

use std::collections::BTreeMap;

fn main() {
    let mut estoque: BTreeMap<&str, u32> = BTreeMap::new();
    estoque.insert("mouse", 12);
    estoque.insert("teclado", 5);
    estoque.insert("monitor", 3);

    for (nome, quantidade) in &estoque {
        println!("{nome}: {quantidade}");
    }

    println!("primeiro: {:?}", estoque.first_key_value());
    println!("último: {:?}", estoque.last_key_value());

    for (nome, quantidade) in estoque.range("m"..="t") {
        println!("range: {nome} = {quantidade}");
    }

    *estoque.entry("mouse").or_insert(0) += 1;
    println!("mouse agora: {:?}", estoque.get("mouse"));
}
