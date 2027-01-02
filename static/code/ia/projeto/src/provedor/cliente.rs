use crate::erro::Erro;
use crate::provedor::{Modelo, Provedor, deepseek, gemini, ollama, openai};

/// Escolhe o provider configurado e devolve um modelo pronto para o agente.
pub fn criar(provedor: Provedor) -> Result<Modelo, Erro> {
    match provedor {
        Provedor::Ollama => Ok(ollama::modelo()),
        Provedor::DeepSeek => deepseek::modelo(),
        Provedor::OpenAI => openai::modelo(),
        Provedor::Gemini => gemini::modelo(),
    }
}
