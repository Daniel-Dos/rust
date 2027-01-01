//! Leases com expiração e fencing tokens sobre o quórum.

use crate::quorum::{ArmazemQuorum, ErroQuorum};
use crate::rede::RedeSimulada;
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
    #[must_use]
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
    #[must_use]
    pub fn novo() -> Self {
        Self {
            proximo_token: 1,
            atual: None,
        }
    }

    #[must_use]
    pub fn proximo_token(&self) -> u64 {
        self.proximo_token
    }

    #[must_use]
    pub fn atual(&self) -> Option<&Lease> {
        self.atual.as_ref()
    }

    /// # Errors
    /// Devolve `LeaseAtiva` enquanto o lease atual ainda não expirou.
    pub fn conceder(
        &mut self,
        dono: &str,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        if let Some(atual) = &self.atual
            && atual.valido(agora_ms)
        {
            return Err(ErroLease::LeaseAtiva {
                dono: atual.dono.clone(),
                token: atual.token,
            });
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

    /// # Errors
    /// Devolve `TokenDesconhecido` se o token não é o atual e `Expirada` se
    /// o lease já passou do prazo.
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
    #[must_use]
    pub fn novo() -> Self {
        Self {
            quorum: ArmazemQuorum::novo(),
            ultimo_token: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn ultimo_token(&self, chave: &str) -> u64 {
        self.ultimo_token.get(chave).copied().unwrap_or(0)
    }

    /// # Errors
    /// Devolve `TokenObsoleto` se o token for menor que o último da chave ou
    /// `SemQuorum` se a escrita não obtiver maioria.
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

    /// # Errors
    /// Repassa o erro de quórum da leitura.
    pub fn ler(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
    ) -> Result<Option<(u64, String)>, ErroQuorum> {
        self.quorum.ler(rede, chave)
    }

    #[must_use]
    pub fn quorum(&self) -> &ArmazemQuorum {
        &self.quorum
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fencing_rejeita_lider_antigo() {
        let mut rede = RedeSimulada::nova();
        let mut emissor = EmissorLease::novo();
        let mut armazem = ArmazemFencing::novo();

        let l1 = emissor.conceder("lider-1", rede.agora_ms(), 100).unwrap();
        assert_eq!(
            armazem
                .escrever(&mut rede, l1.token, "sku-1", "v1", "idem-1")
                .unwrap(),
            1
        );
        rede.avancar(100);
        let l2 = emissor.conceder("lider-2", rede.agora_ms(), 100).unwrap();
        assert_eq!(l2.token, 2);
        assert_eq!(
            armazem
                .escrever(&mut rede, l2.token, "sku-1", "v2", "idem-2")
                .unwrap(),
            2
        );
        assert_eq!(
            armazem.escrever(&mut rede, l1.token, "sku-1", "antigo", "idem-3"),
            Err(ErroEscrita::TokenObsoleto {
                recebido: 1,
                atual: 2
            })
        );
    }
}
