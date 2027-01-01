// TODO: implemente leases, tokens de fencing e a integração com o quórum.
//
// Tarefas:
// 1. Reuse o quórum do passo 2 via `#[path]`.
// 2. `EmissorLease` gera tokens crescentes; `conceder` falha com
//    LeaseAtiva enquanto o lease atual não expirou (agora < expira).
// 3. `renovar` exige o token atual, só funciona antes de expirar e mantém
//    o mesmo token estendendo `expira_em_ms`.
// 4. `ArmazemFencing` guarda o último token por chave e rejeita escrita com
//    token menor (`TokenObsoleto`); token igual ou maior é aceito e repassa
//    a escrita ao quórum. Falha de quórum não avança o token.
// 5. Teste bloqueio de novo líder, expiração, renovação, fencing rejeitando
//    líder antigo e falha de quórum.

#![allow(dead_code, unused_variables)]

#[path = "passo-2-quorum-inicial.rs"]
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
        todo!("verificar se o lease ainda está válido em agora_ms")
    }
}

#[derive(Debug)]
pub struct EmissorLease {
    proximo_token: u64,
    atual: Option<Lease>,
}

impl EmissorLease {
    pub fn novo() -> Self {
        todo!("iniciar o próximo token em 1 e sem lease ativo")
    }

    pub fn proximo_token(&self) -> u64 {
        todo!("devolver o próximo token")
    }

    pub fn atual(&self) -> Option<&Lease> {
        todo!("devolver o lease atual")
    }

    pub fn conceder(
        &mut self,
        dono: &str,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        todo!("conceder um lease com token novo se o atual expirou")
    }

    pub fn renovar(
        &mut self,
        token: u64,
        agora_ms: u64,
        duracao_ms: u64,
    ) -> Result<Lease, ErroLease> {
        todo!("renovar o lease atual se o token bater e ainda estiver válido")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroEscrita {
    SemQuorum,
    TokenObsoleto { recebido: u64, atual: u64 },
}

#[derive(Debug, Default)]
pub struct ArmazemFencing {
    quorum: ArmazemQuorum,
    ultimo_token: BTreeMap<String, u64>,
}

impl ArmazemFencing {
    pub fn novo() -> Self {
        todo!("criar quórum e mapa de tokens vazios")
    }

    pub fn ultimo_token(&self, chave: &str) -> u64 {
        todo!("consultar o último token da chave (0 se nunca houve escrita)")
    }

    pub fn escrever(
        &mut self,
        rede: &mut RedeSimulada,
        token: u64,
        chave: &str,
        valor: &str,
        idem: &str,
    ) -> Result<u64, ErroEscrita> {
        todo!("validar token, escrever no quórum e atualizar o maior token")
    }

    pub fn ler(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
    ) -> Result<Option<(u64, String)>, ErroQuorum> {
        todo!("delegar a leitura para o quórum")
    }

    pub fn quorum(&self) -> &ArmazemQuorum {
        &self.quorum
    }
}
