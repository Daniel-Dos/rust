use rig::AgentBuilder;

use crate::agente::prompt;
use crate::erro::Erro;
use crate::provedor::{self, Modelo};

/// Lê o provider configurado, monta o agente e faz uma pergunta.
pub async fn perguntar(pergunta: &str) -> Result<String, Erro> {
    let selecionado = provedor::de_ambiente()?;
    let modelo = provedor::criar(selecionado)?;

    responder_com(modelo, pergunta).await
}

/// Caminho único do agente, igual para Ollama, DeepSeek, OpenAI e Gemini.
async fn responder_com(modelo: Modelo, pergunta: &str) -> Result<String, Erro> {
    let agente = AgentBuilder::new(modelo).preamble(prompt::SISTEMA).build();

    let resposta = agente.prompt(pergunta).await?;

    Ok(resposta.output())
}

#[cfg(test)]
mod testes {
    use rig::Model;
    use rig::test_utils::MockTurn;

    use super::*;

    const PERGUNTA: &str = "O que é ownership?";
    const RESPOSTA: &str = "Ownership é a regra que dá a cada valor um único dono por vez.";

    #[tokio::test]
    async fn agente_envia_prompt_de_sistema_e_devolve_a_resposta_do_modelo() {
        let dublê = Model::from_turns([MockTurn::text(RESPOSTA)]);
        let modelo = dublê.clone().erase();

        let resposta = responder_com(modelo, PERGUNTA)
            .await
            .expect("resposta do dublê");

        assert_eq!(resposta, RESPOSTA);

        let requisicoes = dublê.requests();
        assert_eq!(requisicoes.len(), 1);
        assert_eq!(requisicoes[0].system_instructions(), Some(prompt::SISTEMA));
        let ultima_mensagem = requisicoes[0]
            .chat_history
            .last()
            .expect("mensagem da pergunta");
        assert_eq!(ultima_mensagem.rag_text().as_deref(), Some(PERGUNTA));
    }
}
