// TODO: implemente o quórum de escrita e leitura do Módulo 08.
//
// Tarefas:
// 1. Reuse RedeSimulada/RelogioManual do passo 1 via `#[path]`.
// 2. Defina QUORUM_ESCRITA=2, QUORUM_LEITURA=2 e ErroQuorum.
// 3. Cada nó guarda `VersaoValor { versao, valor }` por chave.
// 4. `escrever` gera uma versão nova, envia PUT por RPC a todos os nós,
//    conta acks `OK|versao` e só confirma com >= QUORUM_ESCRITA.
//    Repetir o mesmo `idem` devolve a versão já confirmada sem reaplicar.
// 5. `ler` envia GET aos três nós, exige >= QUORUM_LEITURA respostas e
//    devolve a maior versão entre os `VALOR|versao|valor` recebidos.
// 6. Teste quórum normal, um nó fora, dois nós fora, idempotência e
//    leitura com réplica atrasada.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-transporte-inicial.rs"]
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
        todo!("criar NOS mapas vazios e estado inicial")
    }

    pub fn proxima_versao(&self) -> u64 {
        todo!("devolver a última versão confirmada")
    }

    pub fn valor_local(&self, no: usize, chave: &str) -> Option<&VersaoValor> {
        todo!("consultar o mapa local de um nó")
    }

    pub fn escrever(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
        valor: &str,
        idem: &str,
    ) -> Result<u64, ErroQuorum> {
        todo!("enviar PUT, contar acks e confirmar com QUORUM_ESCRITA")
    }

    pub fn ler(
        &mut self,
        rede: &mut RedeSimulada,
        chave: &str,
    ) -> Result<Option<(u64, String)>, ErroQuorum> {
        todo!("enviar GET, exigir QUORUM_LEITURA e escolher a maior versão")
    }
}
