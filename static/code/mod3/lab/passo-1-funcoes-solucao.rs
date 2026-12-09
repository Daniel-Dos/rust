// Passo 1 (solução): extrair funções do `main`.

#[derive(Debug)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn imprimir_produto(produto: &Produto) {
    println!(
        "#{:02} {:<10} R$ {:>7.2}",
        produto.id, produto.nome, produto.preco
    );
}

fn listar(produtos: &Vec<Produto>) {
    for produto in produtos {
        imprimir_produto(produto);
    }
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

    listar(&produtos);
}
