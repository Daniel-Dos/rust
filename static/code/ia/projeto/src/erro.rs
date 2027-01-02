use std::error::Error;

use rig::completion::PromptError;
use thiserror::Error;

/// Erros que podem encerrar uma pergunta do `estante`.
#[derive(Debug, Error)]
pub enum Erro {
    #[error("provedor desconhecido: {0}. Use ollama, deepseek, openai ou gemini")]
    ProvedorDesconhecido(String),

    #[error("não foi possível iniciar o provedor {provedor}: {fonte}")]
    IniciarProvedor {
        provedor: &'static str,
        #[source]
        fonte: Box<dyn Error + Send + Sync>,
    },

    #[error("falha ao perguntar ao modelo: {0}")]
    Agente(#[source] Box<PromptError>),
}

impl From<PromptError> for Erro {
    fn from(erro: PromptError) -> Self {
        Self::Agente(Box::new(erro))
    }
}
