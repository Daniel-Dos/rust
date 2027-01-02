use rig::providers::{deepseek, openai::OpenAI};

use crate::erro::Erro;
use crate::provedor::Modelo;

/// Modelo DeepSeek padrão do exemplo.
pub const MODELO: &str = deepseek::DEEPSEEK_V4_FLASH;

/// Lê `DEEPSEEK_API_KEY` e devolve o modelo apagado.
pub fn modelo() -> Result<Modelo, Erro> {
    let cliente = deepseek::from_env().map_err(|fonte| Erro::IniciarProvedor {
        provedor: "DeepSeek",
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
        let modelo = apagar(deepseek::new("chave-de-teste"));

        assert_eq!(modelo.id(), Some(MODELO));
    }
}
