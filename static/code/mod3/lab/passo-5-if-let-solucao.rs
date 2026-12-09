// Passo 5 (solução): `if let` e `while let`.

#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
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
        },
        Produto {
            id: 2,
            nome: String::from("Mouse"),
        },
    ];

    if let Some(produto) = buscar(&produtos, 2) {
        println!("Encontrado: {}", produto.nome);
    } else {
        println!("Produto não encontrado");
    }

    let mut fila = vec!["criar", "atualizar", "remover"];
    while let Some(op) = fila.pop() {
        println!("Executando: {op}");
    }
}
