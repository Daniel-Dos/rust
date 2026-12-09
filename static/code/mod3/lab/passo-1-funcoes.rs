// Passo 1: extrair funções do `main`.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: escreva `imprimir_produto(produto: &Produto)` que imprime id, nome e preço.
// TODO 2: escreva `listar(produtos: &Vec<Produto>)` que chama `imprimir_produto`
// para cada item.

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

    // TODO 3: chame `listar(&produtos)` aqui.
    let _ = &produtos; // remova esta linha ao concluir o TODO 3
}
