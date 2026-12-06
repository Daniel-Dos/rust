// Prática 3: mapas, estoque com `HashMap`.
//
// Tarefas:
//   1. consulte "teclado" e trate `Some` e `None` com `match`;
//   2. adicione "webcam" com `entry().or_insert(0)` e incremente;
//   3. remova "monitor" e imprima o valor removido;
//   4. conte as palavras da frase e mostre quantas vezes "o" aparece.

use std::collections::HashMap;

fn main() {
    let mut estoque: HashMap<&str, u32> = HashMap::new();
    estoque.insert("teclado", 10);
    estoque.insert("mouse", 25);
    estoque.insert("monitor", 3);

    // TODO 1: consulte "teclado" com `.get()` e use `match`.

    // TODO 2: use `entry("webcam").or_insert(0)` e incremente com `*`.

    // TODO 3: remova "monitor" e imprima o `Option` devolvido.

    let frase = "o rato roeu a roupa do rei de roma e o rato roeu o robe";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    contagem.insert("o", 0); // ponto de partida; o TODO abaixo vai contar
    // TODO 4: percorra `frase.split_whitespace()` e conte com `entry`.
    println!("Frase: {frase}");
    println!("{contagem:?}");
}
