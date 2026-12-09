// Passo 2 (solução): alterar com &mut e respeitar a exclusividade.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn imprimir(produto: &Produto) {
    println!("#{} {} | R$ {:.2}", produto.id, produto.nome, produto.preco);
}

fn aplicar_desconto(produto: &mut Produto, percentual: f64) {
    produto.preco -= produto.preco * percentual / 100.0;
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

    aplicar_desconto(&mut produtos[0], 10.0);
    aplicar_desconto(&mut produtos[1], 25.0);

    // A leitura acontece depois que os empréstimos mutáveis terminaram.
    for produto in &produtos {
        imprimir(produto);
    }
}
