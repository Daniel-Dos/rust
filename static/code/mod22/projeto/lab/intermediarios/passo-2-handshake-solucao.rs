//! Passo 2 do laboratório: handshake e sessão sobre os quadros do passo 1.
//!
//! Rode os testes a partir desta pasta com
//! `rustc --edition 2024 --test passo-2-handshake-solucao.rs`.

#[path = "passo-1-protocolo-solucao.rs"]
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
        Self {
            estado: Estado::AguardandoHandshake,
            suportada: (versao::MINIMA, versao::MAXIMA),
        }
    }

    pub fn versao(&self) -> Option<u8> {
        match self.estado {
            Estado::Pronta { versao } => Some(versao),
            _ => None,
        }
    }

    fn erro(&mut self, id: u32, versao: u8, codigo: u16, mensagem: &str, fecha: bool) -> Acao {
        let quadro = Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, mensagem));
        if fecha {
            self.estado = Estado::Fechada;
            Acao::Fechar(Some(quadro))
        } else {
            Acao::Responder(quadro)
        }
    }

    pub fn receber(&mut self, quadro: Quadro) -> Acao {
        match self.estado {
            Estado::Fechada => Acao::Fechar(None),

            Estado::AguardandoHandshake => {
                if quadro.opcode != opcode::HELLO || quadro.versao != versao::HANDSHAKE {
                    return self.erro(
                        quadro.id,
                        0,
                        codigo_erro::HANDSHAKE_OBRIGATORIO,
                        "envie HELLO antes de qualquer requisicao",
                        true,
                    );
                }
                let faixa = match decodificar_hello(&quadro.payload) {
                    Ok(faixa) => faixa,
                    Err(motivo) => {
                        return self.erro(
                            quadro.id,
                            0,
                            codigo_erro::PAYLOAD_INVALIDO,
                            &motivo.to_string(),
                            true,
                        );
                    }
                };
                let menor = faixa.0.max(self.suportada.0);
                let maior = faixa.1.min(self.suportada.1);
                if menor > maior {
                    return self.erro(
                        quadro.id,
                        0,
                        codigo_erro::VERSAO_NAO_SUPORTADA,
                        "servidor suporta a versao 1",
                        true,
                    );
                }
                let escolhida = maior;
                self.estado = Estado::Pronta { versao: escolhida };
                let payload = codificar_welcome(escolhida, MAX_QUADRO as u32);
                Acao::Responder(Quadro::novo(escolhida, opcode::WELCOME, quadro.id, payload))
            }

            Estado::Pronta { versao } => {
                if quadro.opcode == opcode::HELLO || quadro.versao != versao {
                    return self.erro(
                        quadro.id,
                        versao,
                        codigo_erro::PAYLOAD_INVALIDO,
                        "versao ou opcode fora do contrato da sessao",
                        true,
                    );
                }
                match quadro.opcode {
                    opcode::GET | opcode::PUT | opcode::DELETE | opcode::SCAN => {
                        Acao::Processar(quadro)
                    }
                    _ => self.erro(
                        quadro.id,
                        versao,
                        codigo_erro::OPCODE_DESCONHECIDO,
                        "opcode nao faz parte da versao 1",
                        false,
                    ),
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn hello(min: u8, max: u8) -> Quadro {
        Quadro::novo(0, opcode::HELLO, 1, codificar_hello(min, max))
    }

    fn get(versao: u8) -> Quadro {
        Quadro::novo(versao, opcode::GET, 2, codificar_chave(b"k").unwrap())
    }

    fn codigo(acao: &Acao) -> Option<u16> {
        match acao {
            Acao::Responder(q) | Acao::Fechar(Some(q)) if q.opcode == opcode::ERRO => {
                Some(decodificar_erro(&q.payload).unwrap().0)
            }
            _ => None,
        }
    }

    #[test]
    fn handshake_escolhe_a_maior_versao_comum() {
        let mut s = Sessao::nova();
        let Acao::Responder(welcome) = s.receber(hello(1, 3)) else {
            panic!("esperava WELCOME");
        };
        assert_eq!(welcome.opcode, opcode::WELCOME);
        assert_eq!(welcome.versao, 1);
        assert_eq!(decodificar_welcome(&welcome.payload).unwrap().0, 1);
        assert_eq!(s.versao(), Some(1));
        assert_eq!(s.receber(get(1)), Acao::Processar(get(1)));
    }

    #[test]
    fn requisicao_antes_do_hello_fecha_com_erro() {
        let mut s = Sessao::nova();
        let acao = s.receber(get(1));
        assert_eq!(codigo(&acao), Some(codigo_erro::HANDSHAKE_OBRIGATORIO));
        assert!(matches!(acao, Acao::Fechar(Some(_))));
        assert_eq!(s.versao(), None);
    }

    #[test]
    fn faixa_sem_intersecao_fecha_com_erro_de_versao() {
        let mut s = Sessao::nova();
        let acao = s.receber(hello(2, 3));
        assert_eq!(codigo(&acao), Some(codigo_erro::VERSAO_NAO_SUPORTADA));
        assert!(matches!(acao, Acao::Fechar(Some(_))));
    }

    #[test]
    fn versao_diferente_da_negociada_fecha() {
        let mut s = Sessao::nova();
        let _ = s.receber(hello(1, 1));
        let acao = s.receber(get(2));
        assert!(matches!(acao, Acao::Fechar(Some(_))));
        assert_eq!(s.versao(), None);
    }

    #[test]
    fn opcode_desconhecido_responde_erro_e_mantem_a_sessao() {
        let mut s = Sessao::nova();
        let _ = s.receber(hello(1, 1));
        let estranho = Quadro::novo(1, 0x7F, 3, vec![]);
        let acao = s.receber(estranho);
        assert_eq!(codigo(&acao), Some(codigo_erro::OPCODE_DESCONHECIDO));
        assert!(matches!(acao, Acao::Responder(_)));
        assert_eq!(s.versao(), Some(1));
    }

    #[test]
    fn segundo_hello_quando_a_sessao_ja_esta_pronta_fecha() {
        let mut s = Sessao::nova();
        let _ = s.receber(hello(1, 1));
        let acao = s.receber(hello(1, 1));
        assert!(matches!(acao, Acao::Fechar(Some(_))));
    }
}
