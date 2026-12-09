// Passo 2 (solução): busca com retorno antecipado.

#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn buscar(produtos: &Vec<Produto>, id: u32) -> Option<&Produto> {
    for produto in produtos {
        if produto.id == id {
            return Some(produto);
        }
    }
    None
}

fn main() {
    let produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Teclado"),
            preco: 199.90,
        },
        Produto {
            id: 2,
            nome: String::from("Mouse"),
            preco: 89.90,
        },
    ];

    match buscar(&produtos, 2) {
        Some(produto) => println!("Encontrado: {}", produto.nome),
        None => println!("Não encontrado"),
    }

    match buscar(&produtos, 9) {
        Some(produto) => println!("Encontrado: {}", produto.nome),
        None => println!("Não encontrado"),
    }
}
