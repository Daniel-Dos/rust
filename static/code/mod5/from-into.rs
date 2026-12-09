// From define a conversão; Into vem de graça para todo tipo que tem From.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    nome: String,
    preco: f64,
}

impl From<&str> for Produto {
    fn from(nome: &str) -> Self {
        Self {
            nome: nome.to_string(),
            preco: 0.0,
        }
    }
}

impl From<(&str, f64)> for Produto {
    fn from((nome, preco): (&str, f64)) -> Self {
        Self {
            nome: nome.to_string(),
            preco,
        }
    }
}

fn main() {
    // As três formas produzem um Produto por dois caminhos de conversão.
    let a = Produto::from("Teclado");
    let b: Produto = "Mouse".into();
    let c: Produto = ("Monitor", 1299.0).into();

    println!("{a:?}");
    println!("{b:?}");
    println!("{c:?}");
}
