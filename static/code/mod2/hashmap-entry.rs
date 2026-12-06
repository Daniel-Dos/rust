// `entry().or_insert()`: inserir apenas quando a chave não existe.

use std::collections::HashMap;

fn main() {
    let mut estoque: HashMap<&str, u32> = HashMap::new();

    // Se "teclado" não existir, insere 0. Em ambos os casos,
    // devolve uma referência mutável (&mut u32) para o valor.
    let quantidade = estoque.entry("teclado").or_insert(0);
    *quantidade += 1; // o `*` altera o valor por trás da referência
    println!("Teclado: {}", estoque["teclado"]);

    // A forma compacta, muito comum: incrementar em uma linha.
    *estoque.entry("mouse").or_insert(0) += 1;
    *estoque.entry("mouse").or_insert(0) += 1;

    // Contar palavras é o caso de uso clássico.
    let frase = "rust é rápido e rust é seguro";
    let mut contagem: HashMap<&str, u32> = HashMap::new();

    for palavra in frase.split_whitespace() {
        *contagem.entry(palavra).or_insert(0) += 1;
    }

    println!("Rust aparece {} vezes", contagem["rust"]);
    println!("{contagem:?}");
}
