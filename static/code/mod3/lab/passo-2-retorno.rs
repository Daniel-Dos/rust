// Passo 2: busca com retorno antecipado.

#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO: percorra `produtos` com `for`; se `produto.id == id`, use
// `return Some(produto);`. Ao terminar o laço, devolva `None`.
fn buscar(produtos: &Vec<Produto>, id: u32) -> Option<&Produto> {
    let _ = (produtos, id);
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
