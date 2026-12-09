// Bounds dizem qual comportamento o tipo genérico precisa ter.

use std::fmt::Display;

trait Resumo {
    fn resumo(&self) -> String;
}

struct Produto {
    nome: String,
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("produto {}", self.nome)
    }
}

impl Display for Produto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.nome)
    }
}

// Um bound simples.
fn imprimir_tudo<T: Display>(itens: &[T]) {
    for item in itens {
        println!("{item}");
    }
}

// Vários bounds com where deixam a assinatura legível.
fn descrever<T>(item: &T) -> String
where
    T: Resumo + Display,
{
    format!("{item}: {}", item.resumo())
}

// impl Trait no argumento é açúcar para um parâmetro genérico.
fn notificar(item: &impl Resumo) {
    println!("novo: {}", item.resumo());
}

fn main() {
    let produtos = [
        Produto {
            nome: String::from("Teclado"),
        },
        Produto {
            nome: String::from("Mouse"),
        },
    ];

    imprimir_tudo(&produtos);
    println!("{}", descrever(&produtos[0]));
    notificar(&produtos[1]);
}
