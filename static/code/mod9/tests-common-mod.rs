// tests/common/mod.rs
// Submódulo compartilhado: não vira um crate de teste próprio.

use crud_core::Repositorio;

pub fn repositorio_vazio() -> Repositorio {
    Repositorio::novo()
}
