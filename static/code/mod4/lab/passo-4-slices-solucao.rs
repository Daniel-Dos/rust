// Passo 4 (solução): devolver fatias e empréstimos em vez de índices.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn mais_barato(produtos: &[Produto]) -> Option<&Produto> {
    produtos.iter().reduce(|a, b| if b.preco < a.preco { b } else { a })
}

fn primeira_palavra(texto: &str) -> &str {
    match texto.find(' ') {
        Some(indice) => &texto[..indice],
        None => texto,
    }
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

    match mais_barato(&produtos) {
        Some(produto) => println!("mais barato: {} por R$ {:.2}", produto.nome, produto.preco),
        None => println!("catálogo vazio"),
    }

    // A fatia devolvida aponta para dentro de `produtos[1].nome`.
    let palavra = primeira_palavra(&produtos[1].nome);
    println!("primeira palavra: {palavra}");
}
