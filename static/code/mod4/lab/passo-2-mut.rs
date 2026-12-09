// Passo 2: alterar com &mut e respeitar a exclusividade.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: escreva `aplicar_desconto(produto: &mut Produto, percentual: f64)`.
// TODO 2: chame a função para os dois produtos.
// TODO 3: confirme que o `for` de leitura vem depois dos empréstimos mutáveis.

fn imprimir(produto: &Produto) {
    println!("#{} {} | R$ {:.2}", produto.id, produto.nome, produto.preco);
}

fn main() {
    let mut produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Teclado"),
            preco: 200.0,
        },
        Produto {
            id: 2,
            nome: String::from("Mouse"),
            preco: 100.0,
        },
    ];

    // TODO 2: aplique 10% no primeiro e 25% no segundo.
    produtos[0].preco += 0.0; // remova esta linha ao concluir o TODO 2

    for produto in &produtos {
        imprimir(produto);
    }
}
