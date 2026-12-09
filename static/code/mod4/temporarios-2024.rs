// Edition 2024: o temporário do borrow é destruído antes das variáveis locais.

use std::cell::RefCell;

fn tamanho() -> usize {
    let c = RefCell::new("texto");

    // O temporário de `c.borrow()` é destruído no fim da expressão,
    // antes de `c` sair de escopo. Isso compila a partir da edition 2024.
    c.borrow().len()
}

fn main() {
    println!("tamanho = {}", tamanho());
}
