// TODO: implemente o handshake e o estado da sessão.
//
// Tarefas:
// 1. `Sessao::nova` começa em `AguardandoHandshake` com faixa
//    `versao::MINIMA..=versao::MAXIMA`.
// 2. Antes do handshake aceite só HELLO com versão 0; outro quadro gera
//    HANDSHAKE_OBRIGATORIO e fecha.
// 3. Calcule a interseção das faixas e escolha a maior versão comum; sem
//    interseção, responda VERSAO_NAO_SUPORTADA e feche.
// 4. Em `Pronta`, recuse HELLO repetido ou versão diferente fechando; aceite
//    GET/PUT/DELETE/SCAN e responda OPCODE_DESCONHECIDO sem fechar para o resto.
// 5. Devolva `Responder`, `Processar` ou `Fechar` em vez de escrever no socket.
// 6. Escreva os testes descritos no laboratório.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-protocolo-inicial.rs"]
mod protocolo;

use protocolo::*;

/// O que o servidor deve fazer depois de receber um quadro.
#[derive(Debug, PartialEq, Eq)]
pub enum Acao {
    /// Responder e continuar lendo a mesma conexão.
    Responder(Quadro),
    /// Repassar a requisição para o handler do armazém.
    Processar(Quadro),
    /// Enviar o quadro (se houver) e fechar a conexão.
    Fechar(Option<Quadro>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    AguardandoHandshake,
    Pronta { versao: u8 },
    Fechada,
}

pub struct Sessao {
    estado: Estado,
    suportada: (u8, u8),
}

impl Sessao {
    pub fn nova() -> Self {
        todo!("iniciar aguardando handshake com a faixa suportada")
    }

    pub fn versao(&self) -> Option<u8> {
        todo!("devolver a versão negociada quando a sessão está pronta")
    }

    fn erro(&mut self, id: u32, versao: u8, codigo: u16, mensagem: &str, fecha: bool) -> Acao {
        todo!("montar quadro ERRO e fechar ou apenas responder")
    }

    pub fn receber(&mut self, quadro: Quadro) -> Acao {
        todo!("validar handshake, negociar versão e despachar opcodes")
    }
}
