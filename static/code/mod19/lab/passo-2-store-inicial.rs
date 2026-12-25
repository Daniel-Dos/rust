// TODO: implemente o adapter em memoria da porta `Armazem`.
//
// Tarefas:
// 1. Guarde um `BTreeMap<String, Vec<u8>>` protegido por `Mutex<...>`.
// 2. Use `Arc` para que o handle clonado compartilhe o mesmo estado.
// 3. Converta lock envenenado em `ErroArmazem::FalhaInterna`.
// 4. Devolva `NaoEncontrado(chave.clone())` quando a chave nao existir.
// 5. Em `listar`, filtre por prefixo e devolva as chaves em ordem.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use armazem_core::{Armazem, Chave, ErroArmazem, Resultado, Valor};

#[derive(Clone, Default)]
pub struct Memoria {
    dados: Arc<Mutex<BTreeMap<String, Vec<u8>>>>,
}

impl Memoria {
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }
}

impl Armazem for Memoria {
    fn inserir(&self, _chave: Chave, _valor: Valor) -> Resultado<()> {
        todo!("inserir no mapa protegido pelo Mutex")
    }

    fn obter(&self, _chave: &Chave) -> Resultado<Valor> {
        todo!("buscar, clonar bytes e devolver ErroArmazem::NaoEncontrado")
    }

    fn remover(&self, _chave: &Chave) -> Resultado<Valor> {
        todo!("remover e devolver o valor removido")
    }

    fn listar(&self, _prefixo: &str) -> Resultado<Vec<Chave>> {
        todo!("filtrar chaves por prefixo e reconstruir com Chave::nova")
    }
}
