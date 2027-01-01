//! Passo 2 do laboratório do Módulo 08: quórum de escrita e leitura.
//!
//! Usa a rede e o relógio simulados do passo 1. Cada nó guarda versão e
//! valor por chave; um cliente (nó `CLIENTE`) fala com os três nós por
//! mensagens e exige `QUORUM_ESCRITA` acks ou `QUORUM_LEITURA` respostas.
//! Rode com `rustc --edition 2024 --test passo-2-quorum-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-1-transporte-solucao.rs"]
pub mod base;

use base::{CLIENTE, NOS, RedeSimulada};
use std::collections::BTreeMap;

pub const QUORUM_ESCRITA: usize = 2;
pub const QUORUM_LEITURA: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroQuorum {
    Indisponivel,
    RespostaInvalida(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersaoValor {
    pub versao: u64,
    pub valor: String,
}

#[derive(Debug, Default)]
pub struct ArmazemQuorum {
    nos: Vec<BTreeMap<String, VersaoValor>>,
    proxima_versao: u64,
    idempotencia: BTreeMap<String, u64>,
    pub aplicacoes: usize,
    pub acks_escrita: usize,
    pub respostas_leitura: usize,
}

impl ArmazemQuorum {
    pub fn novo() -> Self {
        Self {
            nos: (0..NOS).map(|_| BTreeMap::new()).collect(),
            ..Self::default()
        }
    }

    pub fn proxima_versao(&self) -> u64 {
        self.proxima_versao
    }

    pub fn valor_local(&self, no: usize, chave: &str) -> Option<&VersaoValor> {
        self.nos[no].get(chave)
    }

    fn processar_no(&mut self, no: usize, payload: &str) -> String {
        let partes: Vec<&str> = payload.split('|').collect();
        match partes.as_slice() {
            ["PUT", idem, versao, chave, valor] => {
                let Ok(versao) = versao.parse::<u64>() else {
                    return "ERRO|versao invalida".to_owned();
                };
                let vv = VersaoValor {
                    versao,
                    valor: (*valor).to_owned(),
                };
                let actual = self.nos[no].get(*chave);
                let muda = match actual {
                    Some(atual) => atual.versao < versao,
                    None => true,
                };
                if muda {
                    self.nos[no].insert((*chave).to_owned(), vv.clone());
                    self.aplicacoes += 1;
                }
                // Repetir a mesma mensagem com o mesmo idem devolve a mesma
                // versão sem reaplicar: o nó também é idempotente por versão.
                let _ = idem;
                format!("OK|{}", vv.versao)
            }
            ["GET", chave] => match self.nos[no].get(*chave) {
                Some(vv) => format!("VALOR|{}|{}", vv.versao, vv.valor),
                None => "AUSENTE".to_owned(),
            },
            _ => "ERRO|payload invalido".to_owned(),
        }
    }

    fn rpc(&mut self, rede: &mut RedeSimulada, payload: &str) -> Vec<String> {
        for no in 0..NOS {
            rede.enviar(CLIENTE, no, payload.as_bytes().to_vec());
        }
        let mut respostas = Vec::new();
        loop {
            let envelopes = rede.entregar_proximas();
            if envelopes.is_empty() {
                break;
            }
            for envelope in envelopes {
                if envelope.de == CLIENTE && envelope.para < NOS {
                    let pedido = String::from_utf8_lossy(&envelope.payload).into_owned();
                    let resposta = self.processar_no(envelope.para, &pedido);
                    rede.enviar(envelope.para, CLIENTE, resposta.into_bytes());
                } else if envelope.para == CLIENTE {
                    let resposta = String::from_utf8_lossy(&envelope.payload).into_owned();
                    respostas.push(resposta);
                }
            }
        }
        respostas
    }

    pub fn escrever(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
        valor: &str,
        idem: &str,
    ) -> Result<u64, ErroQuorum> {
        if let Some(&versao) = self.idempotencia.get(idem) {
            return Ok(versao);
        }
        let versao = self.proxima_versao + 1;
        let payload = format!("PUT|{idem}|{versao}|{chave}|{valor}");
        let respostas = self.rpc(rede, &payload);
        let acks = respostas
            .iter()
            .filter(|r| r.starts_with("OK|"))
            .count();
        self.acks_escrita = acks;
        if acks >= QUORUM_ESCRITA {
            self.proxima_versao = versao;
            self.idempotencia.insert(idem.to_owned(), versao);
            Ok(versao)
        } else {
            Err(ErroQuorum::Indisponivel)
        }
    }

    pub fn ler(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
    ) -> Result<Option<(u64, String)>, ErroQuorum> {
        let respostas = self.rpc(rede, &format!("GET|{chave}"));
        self.respostas_leitura = respostas.len();
        if respostas.len() < QUORUM_LEITURA {
            return Err(ErroQuorum::Indisponivel);
        }
        let mut melhor: Option<(u64, String)> = None;
        for resposta in respostas {
            let partes: Vec<&str> = resposta.split('|').collect();
            match partes.as_slice() {
                ["VALOR", versao, valor] => {
                    let Ok(versao) = versao.parse::<u64>() else {
                        return Err(ErroQuorum::RespostaInvalida(resposta));
                    };
                    if melhor
                        .as_ref()
                        .is_none_or(|(atual, _)| versao > *atual)
                    {
                        melhor = Some((versao, (*valor).to_owned()));
                    }
                }
                ["AUSENTE"] => {}
                _ => return Err(ErroQuorum::RespostaInvalida(resposta)),
            }
        }
        Ok(melhor)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escrita_e_leitura_usam_quorum() {
        let mut rede = RedeSimulada::nova();
        let mut cluster = ArmazemQuorum::novo();
        let versao = cluster.escrever(&mut rede, "sku-1", "abc", "idem-1").unwrap();
        assert_eq!(versao, 1);
        assert_eq!(cluster.acks_escrita, 3);
        assert_eq!(
            cluster.ler(&mut rede, "sku-1").unwrap(),
            Some((1, "abc".to_owned()))
        );
        assert_eq!(cluster.respostas_leitura, 3);
    }

    #[test]
    fn um_no_fora_ainda_permite_quorum() {
        let mut rede = RedeSimulada::nova();
        let mut cluster = ArmazemQuorum::novo();
        cluster.escrever(&mut rede, "sku-1", "v1", "idem-1").unwrap();
        rede.particionar(2);
        let versao = cluster.escrever(&mut rede, "sku-1", "v2", "idem-2").unwrap();
        assert_eq!(versao, 2);
        assert_eq!(cluster.acks_escrita, 2);
        assert_eq!(
            cluster.ler(&mut rede, "sku-1").unwrap(),
            Some((2, "v2".to_owned()))
        );
        assert!(cluster.valor_local(2, "sku-1").unwrap().versao == 1);
    }

    #[test]
    fn dois_nos_fora_rejeitam_escrita_e_leitura() {
        let mut rede = RedeSimulada::nova();
        let mut cluster = ArmazemQuorum::novo();
        cluster.escrever(&mut rede, "sku-1", "v1", "idem-1").unwrap();
        rede.particionar(1);
        rede.particionar(2);
        assert_eq!(
            cluster.escrever(&mut rede, "sku-1", "v2", "idem-2"),
            Err(ErroQuorum::Indisponivel)
        );
        assert_eq!(
            cluster.ler(&mut rede, "sku-1"),
            Err(ErroQuorum::Indisponivel)
        );
        assert_eq!(cluster.proxima_versao(), 1);
    }

    #[test]
    fn idempotencia_nao_reaplica_a_mesma_escrita() {
        let mut rede = RedeSimulada::nova();
        let mut cluster = ArmazemQuorum::novo();
        let a = cluster.escrever(&mut rede, "sku-1", "abc", "idem-1").unwrap();
        let aplicacoes = cluster.aplicacoes;
        let b = cluster.escrever(&mut rede, "sku-1", "outro", "idem-1").unwrap();
        assert_eq!(a, b);
        assert_eq!(cluster.proxima_versao(), a);
        assert_eq!(cluster.aplicacoes, aplicacoes);
        assert_eq!(
            cluster.ler(&mut rede, "sku-1").unwrap(),
            Some((a, "abc".to_owned()))
        );
    }

    #[test]
    fn leitura_pega_a_maior_versao_entre_as_respostas() {
        let mut rede = RedeSimulada::nova();
        let mut cluster = ArmazemQuorum::novo();
        cluster.escrever(&mut rede, "sku-1", "v1", "idem-1").unwrap();
        rede.particionar(2);
        cluster.escrever(&mut rede, "sku-1", "v2", "idem-2").unwrap();
        rede.curar(2);
        // O nó 2 voltou com a versão antiga; a leitura consulta os três e
        // escolhe a maior versão.
        assert_eq!(
            cluster.ler(&mut rede, "sku-1").unwrap(),
            Some((2, "v2".to_owned()))
        );
        assert_eq!(cluster.valor_local(2, "sku-1").unwrap().versao, 1);
    }
}
