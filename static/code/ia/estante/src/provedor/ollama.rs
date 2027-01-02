use rig::providers::ollama::Ollama;

use crate::provedor::Modelo;

/// Modelo local padrão do curso, servido pelo Ollama.
pub const MODELO: &str = "gemma4:e2b";

/// Monta o cliente Ollama local e devolve o modelo apagado.
pub fn modelo() -> Modelo {
    Ollama::new().completion(MODELO).erase()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn monta_o_modelo_local_sem_rede() {
        let modelo = modelo();

        assert_eq!(modelo.name(), "ollama");
        assert_eq!(modelo.id(), Some(MODELO));
    }
}
