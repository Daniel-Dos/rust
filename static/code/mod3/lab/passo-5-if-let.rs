// Passo 5: `if let` e `while let`.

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

    // TODO 1: use `if let Some(...)` para tratar a busca do id 2.
    // Se não encontrar, imprima "Produto não encontrado".

    // TODO 2: drene a fila com `while let Some(op) = fila.pop()`.
    #[allow(unused_mut)]
    let mut fila = vec!["criar", "atualizar", "remover"];

    let _ = (buscar(&produtos, 2), fila);
}
