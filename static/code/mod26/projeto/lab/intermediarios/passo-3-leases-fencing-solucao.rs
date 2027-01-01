//! Passo 3 do laboratório do Módulo 08: leases com expiração e fencing.
//!
//! O emissor entrega um lease com token monotônico; o armazenamento aceita
//! escritas com token maior ou igual ao último visto da chave e rejeita o
//! líder antigo que acordou depois do lease expirar.
//! Rode com `rustc --edition 2024 --test passo-3-leases-fencing-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-2-quorum-solucao.rs"]
pub mod base2;

use base2::base::RedeSimulada;
use base2::{ArmazemQuorum, ErroQuorum};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroLease {
    LeaseAtiva { dono: String, token: u64 },
    Expirada,
    TokenDesconhecido,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub dono: String,
    pub token: u64,
    pub expira_em_ms: u64,
}

impl Lease {
    pub fn valido(&self, agora_ms: u64) -> bool {
        agora_ms < self.expira_em_ms
    }
}

#[derive(Debug)]
pub struct EmissorLease {
    proximo_token: u64,
    atual: Option<Lease>,
}

impl EmissorLease {
    pub fn novo() -> Self {
        Self {
            proximo_token: 1,
            atual: None,
        }
    }

    pub fn proximo_token(&self) -> u64 {
        self.proximo_token
    }

    pub fn atual(&self) -> Option<&Lease> {
        self.atual.as_ref()
    }

    pub fn conceder(
        &mut self,
        dono: &str,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        if let Some(atual) = &self.atual {
            if atual.valido(agora_ms) {
                return Err(ErroLease::LeaseAtiva {
                    dono: atual.dono.clone(),
                    token: atual.token,
                });
            }
        }
        let lease = Lease {
            dono: dono.to_owned(),
            token: self.proximo_token,
            expira_em_ms: agora_ms + duracao_ms,
        };
        self.proximo_token += 1;
        self.atual = Some(lease.clone());
        Ok(lease)
    }

    pub fn renovar(
        &mut self,
        token: u64,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        let atual = self.atual.as_mut().ok_or(ErroLease::TokenDesconhecido)?;
        if atual.token != token {
            return Err(ErroLease::TokenDesconhecido);
        }
        if !atual.valido(agora_ms) {
            return Err(ErroLease::Expirada);
        }
        atual.expira_em_ms = agora_ms + duracao_ms;
        Ok(atual.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroEscrita {
    SemQuorum,
    TokenObsoleto { recebido: u64, atual: u64 },
}

/// Camada de armazenamento que valida o token de fencing por chave antes de
/// confirmar a escrita no quórum.
#[derive(Debug, Default)]
pub struct ArmazemFencing {
    quorum: ArmazemQuorum,
    ultimo_token: BTreeMap<String, u64>,
}

impl ArmazemFencing {
    pub fn novo() -> Self {
        Self {
            quorum: ArmazemQuorum::novo(),
            ultimo_token: BTreeMap::new(),
        }
    }

    pub fn ultimo_token(&self, chave: &str) -> u64 {
        self.ultimo_token.get(chave).copied().unwrap_or(0)
    }

    pub fn escrever(
        &mut self,
        rede: &mut RedeSimulada,
        token: u64,
        chave: &str,
        valor: &str,
        idem: &str,
    ) -> Result<u64, ErroEscrita> {
        let atual = self.ultimo_token(chave);
        if token < atual {
            return Err(ErroEscrita::TokenObsoleto {
                recebido: token,
                atual,
            });
        }
        let versao = self
            .quorum
            .escrever(rede, chave, valor, idem)
            .map_err(|_| ErroEscrita::SemQuorum)?;
        self.ultimo_token.insert(chave.to_owned(), token);
        Ok(versao)
    }

    pub fn ler(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
    ) -> Result<Option<(u64, String)>, ErroQuorum> {
        self.quorum.ler(rede, chave)
    }

    pub fn quorum(&self) -> &ArmazemQuorum {
        &self.quorum
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lease_ativo_bloqueia_novo_lider_e_expira() {
        let mut emissor = EmissorLease::novo();
        let l1 = emissor.conceder("lider-1", 0, 100).unwrap();
        assert_eq!(l1.token, 1);
        assert_eq!(
            emissor.conceder("lider-2", 50, 100),
            Err(ErroLease::LeaseAtiva {
                dono: "lider-1".to_owned(),
                token: 1
            })
        );
        assert!(l1.valido(99));
        assert!(!l1.valido(100));
        let l2 = emissor.conceder("lider-2", 100, 100).unwrap();
        assert_eq!(l2.token, 2);
        assert_eq!(emissor.proximo_token(), 3);
    }

    #[test]
    fn renovar_mantem_token_e_estende_prazo() {
        let mut emissor = EmissorLease::novo();
        let l1 = emissor.conceder("lider-1", 0, 100).unwrap();
        let renovado = emissor.renovar(l1.token, 50, 100).unwrap();
        assert_eq!(renovado.token, l1.token);
        assert_eq!(renovado.expira_em_ms, 150);
        assert_eq!(
            emissor.renovar(l1.token, 150, 100),
            Err(ErroLease::Expirada)
        );
        assert_eq!(
            emissor.renovar(99, 60, 100),
            Err(ErroLease::TokenDesconhecido)
        );
    }

    #[test]
    fn fencing_rejeita_escrita_do_lider_antigo() {
        let mut rede = RedeSimulada::nova();
        let mut emissor = EmissorLease::novo();
        let mut armazem = ArmazemFencing::novo();

        let lider1 = emissor.conceder("lider-1", rede.agora_ms(), 100).unwrap();
        let v1 = armazem
            .escrever(&mut rede, lider1.token, "sku-1", "v1", "idem-1")
            .unwrap();
        assert_eq!(v1, 1);

        // O lider1 para; o tempo passa até o lease expirar.
        rede.avancar(100);
        let lider2 = emissor.conceder("lider-2", rede.agora_ms(), 100).unwrap();
        assert_eq!(lider2.token, 2);
        let v2 = armazem
            .escrever(&mut rede, lider2.token, "sku-1", "v2", "idem-2")
            .unwrap();
        assert_eq!(v2, 2);

        // A escrita atrasada do lider1 chega com token 1 < último token 2.
        assert_eq!(
            armazem.escrever(&mut rede, lider1.token, "sku-1", "antigo", "idem-3"),
            Err(ErroEscrita::TokenObsoleto {
                recebido: 1,
                atual: 2
            })
        );
        assert_eq!(
            armazem.ler(&mut rede, "sku-1").unwrap(),
            Some((2, "v2".to_owned()))
        );
        assert_eq!(armazem.ultimo_token("sku-1"), 2);
    }

    #[test]
    fn fencing_exige_quorum_e_nao_avanca_token_em_falha() {
        let mut rede = RedeSimulada::nova();
        let mut armazem = ArmazemFencing::novo();
        rede.particionar(1);
        rede.particionar(2);
        assert_eq!(
            armazem.escrever(&mut rede, 1, "sku-1", "v1", "idem-1"),
            Err(ErroEscrita::SemQuorum)
        );
        assert_eq!(armazem.ultimo_token("sku-1"), 0);
    }

    #[test]
    fn mesmo_token_do_lider_atual_pode_repetir_escritas() {
        let mut rede = RedeSimulada::nova();
        let mut armazem = ArmazemFencing::novo();
        let v1 = armazem.escrever(&mut rede, 1, "sku-1", "a", "idem-1").unwrap();
        let v2 = armazem.escrever(&mut rede, 1, "sku-1", "b", "idem-2").unwrap();
        assert_eq!((v1, v2), (1, 2));
        assert_eq!(
            armazem.escrever(&mut rede, 1, "sku-1", "c", "idem-3").unwrap(),
            3
        );
    }
}
