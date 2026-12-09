// Passo 1: extrair traits do Produto.

#![allow(dead_code)]

use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: declare `trait Identificavel` com `fn id(&self) -> u32`.
trait Identificavel {
    fn id(&self) -> u32;
}

// TODO 2: declare `trait Resumo` com `fn resumo(&self) -> String`.
trait Resumo {
    fn resumo(&self) -> String;
}

// TODO 1: implemente Identificavel para Produto devolvendo self.id.
impl Identificavel for Produto {
    fn id(&self) -> u32 {
        0
    }
}

// TODO 2: implemente Resumo no formato "#id nome: R$ preco".
impl Resumo for Produto {
    fn resumo(&self) -> String {
        String::new()
    }
}

// TODO 3: implemente fmt::Display reaproveitando o resumo.
impl fmt::Display for Produto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "")
    }
}

fn main() {
    let produto = Produto {
        id: 1,
        nome: String::from("Teclado"),
        preco: 199.90,
    };

    println!("id = {}", produto.id());
    println!("{}", produto.resumo());
    println!("{produto}");
}
