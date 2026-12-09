// Option representa ausência; Result representa uma falha com motivo.

struct Produto {
    nome: String,
    preco: f64,
}

fn buscar<'a>(produtos: &'a [Produto], nome: &str) -> Option<&'a Produto> {
    for produto in produtos {
        if produto.nome == nome {
            return Some(produto);
        }
    }
    None
}

fn parse_preco(texto: &str) -> Result<f64, std::num::ParseFloatError> {
    texto.parse::<f64>()
}

fn main() {
    let produtos = [
        Produto {
            nome: String::from("Teclado"),
            preco: 199.90,
        },
        Produto {
            nome: String::from("Mouse"),
            preco: 89.90,
        },
    ];

    // A ausência é esperada: o produto pode simplesmente não existir.
    match buscar(&produtos, "Monitor") {
        Some(produto) => println!("encontrado: {} por R$ {:.2}", produto.nome, produto.preco),
        None => println!("produto não encontrado"),
    }

    // A falha tem motivo: o texto não é um número.
    match parse_preco("abc") {
        Ok(preco) => println!("preço: {preco:.2}"),
        Err(erro) => println!("preço inválido: {erro}"),
    }
}
