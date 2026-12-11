// crates/crud-core/tests/common/mod.rs
// Em `tests/`, um subdiretório `common/` não vira um crate de teste próprio.

use crud_core::{Produto, Repositorio};

pub fn repositorio_com_produtos() -> Repositorio {
    let mut repo = Repositorio::novo();
    repo.inserir(Produto::novo(1, "Teclado", 150.0).unwrap());
    repo.inserir(Produto::novo(2, "Mouse", 80.0).unwrap());
    repo
}
