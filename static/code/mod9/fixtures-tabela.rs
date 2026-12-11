// tests/total.rs
// Teste orientado a tabela e teste que devolve Result.

use crud_core::{Produto, Repositorio};

#[test]
fn total_por_caso() {
    let casos = [
        (vec![], 0.0),
        (vec![("A", 10.0)], 10.0),
        (vec![("A", 10.0), ("B", 2.5)], 12.5),
    ];

    for (entrada, esperado) in casos {
        let produtos: Vec<Produto> = entrada
            .into_iter()
            .enumerate()
            .map(|(id, (nome, preco))| Produto::novo(id as u32, nome, preco).unwrap())
            .collect();

        let obtido = crud_core::total(&produtos);
        assert_eq!(obtido, esperado);
    }
}

#[test]
fn busca_inexistente_retorna_erro() -> Result<(), String> {
    let repo = Repositorio::novo();
    let resultado = repo.buscar(99);
    if resultado.is_err() {
        Ok(())
    } else {
        Err("esperava erro para id inexistente".to_string())
    }
}
