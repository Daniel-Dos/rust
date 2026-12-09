// Passo 1 (solução): emprestar em vez de mover.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn imprimir(produto: &Produto) {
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

    imprimir(&produtos[0]);

    // O vetor continua sendo o dono: nada foi movido.
    println!("ainda tenho {} itens", produtos.len());
    println!("o primeiro é o {}", produtos[0].id);
}
