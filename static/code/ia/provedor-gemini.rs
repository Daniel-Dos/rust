use rig::providers::gemini::{self, Gemini};

use crate::erro::Erro;
use crate::provedor::Modelo;

/// Modelo Gemini padrão do exemplo.
pub const MODELO: &str = gemini::completion::GEMINI_3_8_FLASH;

/// Lê `GEMINI_API_KEY` e devolve o modelo apagado.
pub fn modelo() -> Result<Modelo, Erro> {
    let cliente = Gemini::from_env().map_err(|fonte| Erro::IniciarProvedor {
        provedor: "Gemini",
        fonte: Box::new(fonte),
    })?;

    Ok(apagar(cliente))
}

fn apagar(cliente: Gemini) -> Modelo {
    cliente.completion(MODELO).erase()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn monta_o_modelo_com_chave_ficticia_sem_rede() {
        let modelo = apagar(Gemini::new("chave-de-teste"));

        assert_eq!(modelo.id(), Some(MODELO));
    }
}
