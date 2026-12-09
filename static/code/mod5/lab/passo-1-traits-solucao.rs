// Passo 1 (solução): extrair traits do Produto.

#![allow(dead_code)]

use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

trait Identificavel {
    fn id(&self) -> u32;
}

trait Resumo {
    fn resumo(&self) -> String;
}

impl Identificavel for Produto {
    fn id(&self) -> u32 {
        self.id
    }
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("#{} {}: R$ {:.2}", self.id, self.nome, self.preco)
    }
}

impl fmt::Display for Produto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.resumo())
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
