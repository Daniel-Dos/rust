// tests/repositorio.rs
// Cada arquivo em tests/ é um crate separado e só acessa a API pública.

use crud_core::{Produto, Repositorio};

mod common;

#[test]
fn insere_e_busca_produto() {
    let mut repo = common::repositorio_vazio();

    let produto = Produto::novo(1, "Teclado", 150.0).unwrap();
    repo.inserir(produto);

    let encontrado = repo.buscar(1).unwrap();
    assert_eq!(encontrado.nome, "Teclado");
}

#[test]
#[ignore = "exemplo de teste lento, rode com -- --ignored"]
fn carga_grande() {
    let mut repo = Repositorio::novo();
    for id in 0..10_000 {
        repo.inserir(Produto::novo(id, "Item", 1.0).unwrap());
    }
    assert_eq!(repo.listar().len(), 10_000);
}
