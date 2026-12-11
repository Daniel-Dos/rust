// crates/crud-cli/src/bin/semente.rs
// Binário auxiliar: popula o repositório com dados de exemplo.

use crud_core::{Produto, Repositorio};

fn main() {
    let mut repo = Repositorio::novo();

    for (id, nome, preco) in [
        (1, "Teclado", 150.0),
        (2, "Mouse", 80.0),
        (3, "Monitor", 900.0),
    ] {
        match Produto::novo(id, nome, preco) {
            Ok(produto) => repo.inserir(produto),
            Err(erro) => eprintln!("erro: {erro}"),
        }
    }

    for produto in repo.listar() {
        println!("{}: R$ {:.2}", produto.nome, produto.preco);
    }
}
