use std::str::FromStr;

use crate::erro::Erro;

/// Variável de ambiente que escolhe o provider. Ausente, o padrão é Ollama.
pub const VARIAVEL_AMBIENTE: &str = "ESTANTE_PROVEDOR";

/// Providers que a aula 02 sabe montar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Provedor {
    #[default]
    Ollama,
    DeepSeek,
    OpenAI,
    Gemini,
}

impl FromStr for Provedor {
    type Err = Erro;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "ollama" => Ok(Self::Ollama),
            "deepseek" => Ok(Self::DeepSeek),
            "openai" => Ok(Self::OpenAI),
            "gemini" => Ok(Self::Gemini),
            outro => Err(Erro::ProvedorDesconhecido(outro.to_owned())),
        }
    }
}

/// Lê `ESTANTE_PROVEDOR`. Sem a variável, usa Ollama.
pub fn de_ambiente() -> Result<Provedor, Erro> {
    match std::env::var(VARIAVEL_AMBIENTE) {
        Ok(valor) => interpretar(Some(&valor)),
        Err(std::env::VarError::NotPresent) => Ok(Provedor::default()),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(Erro::ProvedorDesconhecido("valor não textual".to_owned()))
        }
    }
}

/// Interpreta o valor da variável sem tocar no ambiente, para testar a regra.
pub(crate) fn interpretar(valor: Option<&str>) -> Result<Provedor, Erro> {
    match valor.map(str::trim).filter(|valor| !valor.is_empty()) {
        Some(valor) => valor.parse(),
        None => Ok(Provedor::default()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ollama_e_o_padrao_quando_a_variavel_nao_existe() {
        assert_eq!(
            interpretar(None).expect("provedor padrão"),
            Provedor::Ollama
        );
    }

    #[test]
    fn nomes_dos_providers_sao_aceitos_sem_diferenciar_maiusculas() {
        assert_eq!(
            interpretar(Some(" DeepSeek ")).expect("DeepSeek"),
            Provedor::DeepSeek
        );
        assert_eq!(
            interpretar(Some("OPENAI")).expect("OpenAI"),
            Provedor::OpenAI
        );
        assert_eq!(
            interpretar(Some("Gemini")).expect("Gemini"),
            Provedor::Gemini
        );
    }

    #[test]
    fn provedor_desconhecido_retorna_erro_com_orientacao() {
        let erro = interpretar(Some("anthropic")).expect_err("nome inválido");

        assert!(
            erro.to_string()
                .contains("ollama, deepseek, openai ou gemini")
        );
    }
}
