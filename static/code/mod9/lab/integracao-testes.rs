// crates/crud-core/tests/repositorio.rs
// Teste de integração: usa só a API pública do crate.

use crud_core::{ErroRepositorio, Produto, Repositorio};

mod common;

#[test]
fn fluxo_completo_de_crud() {
    let mut repo = common::repositorio_com_produtos();

    let p = repo.buscar(1).unwrap();
    assert_eq!(p.nome, "Teclado");

    repo.remover(1).unwrap();
    assert_eq!(
        repo.buscar(1).unwrap_err(),
        ErroRepositorio::NaoEncontrado(1)
    );
}

#[test]
fn lista_reflete_insercoes() {
    let mut repo = Repositorio::novo();
    repo.inserir(Produto::novo(10, "Monitor", 900.0).unwrap());
    assert_eq!(repo.listar().len(), 1);
}
