use rig::providers::openai::{self, OpenAI};

use crate::erro::Erro;
use crate::provedor::Modelo;

/// Modelo OpenAI padrão do exemplo.
pub const MODELO: &str = openai::GPT_5_4_MINI;

/// Lê `OPENAI_API_KEY` e devolve o modelo apagado.
pub fn modelo() -> Result<Modelo, Erro> {
    let cliente = OpenAI::from_env().map_err(|fonte| Erro::IniciarProvedor {
        provedor: "OpenAI",
        fonte: Box::new(fonte),
    })?;

    Ok(apagar(cliente))
}

fn apagar(cliente: OpenAI) -> Modelo {
    cliente.completion(MODELO).erase()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn monta_o_modelo_com_chave_ficticia_sem_rede() {
        let modelo = apagar(OpenAI::new("chave-de-teste"));

        assert_eq!(modelo.id(), Some(MODELO));
    }
}
