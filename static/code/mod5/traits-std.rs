// Traits da biblioteca padrão cobrem igualdade, cópia, formatação e default.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Default)]
struct Produto {
    nome: String,
    preco: f64,
}

impl fmt::Display for Produto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (R$ {:.2})", self.nome, self.preco)
    }
}

fn main() {
    let original = Produto {
        nome: String::from("Teclado"),
        preco: 199.90,
    };

    let copia = original.clone();

    // Display usa {}; Debug usa {:?}.
    println!("display: {original}");
    println!("debug: {original:?}");
    println!("iguais? {}", original == copia);

    // Default constrói o valor com os padrões de cada campo.
    let vazio = Produto::default();
    println!("vazio: {vazio:?}");
}
