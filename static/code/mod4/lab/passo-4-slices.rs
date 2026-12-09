// Passo 4: devolver fatias e empréstimos em vez de índices.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: devolva o produto de menor preço, ou None se o catálogo estiver vazio.
fn mais_barato(produtos: &[Produto]) -> Option<&Produto> {
    let _ = produtos;
    None
}

// TODO 2: devolva a parte do texto antes do primeiro espaço.
fn primeira_palavra(texto: &str) -> &str {
    texto
}

fn main() {
    let produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Teclado mecânico"),
            preco: 199.90,
        },
        Produto {
            id: 2,
            nome: String::from("Mouse sem fio"),
            preco: 89.90,
        },
    ];

    // TODO 3: use mais_barato e imprima nome e preço sem clone.
    match mais_barato(&produtos) {
        Some(produto) => println!("{}", produto.nome),
        None => println!("catálogo vazio"),
    }

    // TODO 4: use primeira_palavra em "Mouse sem fio".
    let palavra = primeira_palavra(&produtos[1].nome);
    println!("primeira palavra: {palavra}");
}
