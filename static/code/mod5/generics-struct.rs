// Structs e enums também aceitam parâmetros de tipo.

use std::fmt::Display;

struct Ponto<T> {
    x: T,
    y: T,
}

// O impl repete o parâmetro: a implementação vale para qualquer T.
impl<T: Display> Ponto<T> {
    fn mostrar(&self) {
        println!("({}, {})", self.x, self.y);
    }
}

// Dois parâmetros permitem tipos diferentes em cada campo.
struct Par<T, U> {
    primeiro: T,
    segundo: U,
}

fn main() {
    let inteiro = Ponto { x: 1, y: 2 };
    let decimal = Ponto { x: 1.5, y: 2.5 };

    inteiro.mostrar();
    decimal.mostrar();

    let misto = Par {
        primeiro: "Rust",
        segundo: 2024,
    };
    println!("{} {}", misto.primeiro, misto.segundo);

    // Option<T> e Result<T, E> são os enums genéricos que você já usa.
    let presente: Option<i32> = Some(10);
    println!("{presente:?}");
}
