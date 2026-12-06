// Solução de referência da prática 3: mapas.
//
// `.get()` devolve `Option<&u32>`; `entry().or_insert(0)` devolve
// `&mut u32`, por isso o `*` antes do `+=`.

use std::collections::HashMap;

fn main() {
    let mut estoque: HashMap<&str, u32> = HashMap::new();
    estoque.insert("teclado", 10);
    estoque.insert("mouse", 25);
    estoque.insert("monitor", 3);

    match estoque.get("teclado") {
        Some(quantidade) => println!("Teclado: {quantidade} unidades"),
        None => println!("Teclado não cadastrado"),
    }

    *estoque.entry("webcam").or_insert(0) += 1;

    let removido = estoque.remove("monitor");
    println!("Removido: {removido:?}");

    let frase = "o rato roeu a roupa do rei de roma e o rato roeu o robe";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in frase.split_whitespace() {
        *contagem.entry(palavra).or_insert(0) += 1;
    }
    println!("Frase: {frase}");
    println!("{contagem:?}");
    println!("\"o\" aparece {} vezes", contagem["o"]);
}
