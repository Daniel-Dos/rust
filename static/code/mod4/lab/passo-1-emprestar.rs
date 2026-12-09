// Passo 1: emprestar em vez de mover.

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: troque o parâmetro por `&Produto`. O corpo já está pronto.
fn imprimir(produto: Produto) {
    println!(
        "#{} {} | R$ {:.2}",
        produto.id, produto.nome, produto.preco
    );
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

    // TODO 2: remova o `.clone()` e passe uma referência.
    imprimir(produtos[0].clone());

    // TODO 3: este uso só compila se o produto não tiver sido movido.
    println!("ainda tenho {} itens", produtos.len());
    println!("o primeiro é o {}", produtos[0].id);
}
