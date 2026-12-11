// crates/crud-cli/src/main.rs
// O binário só lê argumentos e delega para a biblioteca.

use crud_core::{Produto, Repositorio};

fn main() {
    let mut repo = Repositorio::novo();

    match Produto::novo(1, "Teclado", 150.0) {
        Ok(produto) => repo.inserir(produto),
        Err(erro) => {
            eprintln!("erro: {erro}");
            return;
        }
    }

    match repo.buscar(1) {
        Ok(produto) => println!("{} custa R$ {:.2}", produto.nome, produto.preco),
        Err(erro) => eprintln!("erro: {erro}"),
    }
}
