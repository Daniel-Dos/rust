// TODO: implemente o injetor de falhas e o cenário completo do Módulo 08.
//
// Tarefas:
// 1. Reuse quórum, leases e fencing do passo 3 via `#[path]`.
// 2. `InjetorFalhas` guarda partições, descarte, duplicação e atraso e os
//    aplica a uma `RedeSimulada`.
// 3. `executar_cenario` cria rede, emissor e armazém e roda uma história
//    determinística: escrita com um nó fora, requisição duplicada,
//    expiração de lease, fencing rejeitando líder antigo, escrita sem
//    quórum, retry após curar a rede e terceiro líder.
// 4. Devolva `ResultadoCenario` com linhas, valor final, aplicações,
//    flags de rejeição e tokens.
// 5. Teste determinismo, injeção de falhas, retry idempotente e quórum.

#![allow(dead_code, unused_variables)]

#[path = "passo-3-leases-fencing-inicial.rs"]
pub mod base3;

use base3::base2::base::RedeSimulada;
use base3::{ArmazemFencing, EmissorLease, ErroEscrita};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InjetorFalhas {
    pub particionar: Vec<usize>,
    pub descartar: usize,
    pub duplicar: usize,
    pub atraso_ms: u64,
}

impl InjetorFalhas {
    pub fn novo() -> Self {
        todo!("criar injetor sem falhas")
    }

    pub fn particionar_no(mut self, no: usize) -> Self {
        todo!("adicionar nó à lista de partição")
    }

    pub fn descartar(mut self, quantidade: usize) -> Self {
        todo!("configurar descarte das próximas mensagens")
    }

    pub fn duplicar(mut self, quantidade: usize) -> Self {
        todo!("configurar duplicação das próximas mensagens")
    }

    pub fn atraso(mut self, ms: u64) -> Self {
        todo!("configurar atraso padrão da rede")
    }

    pub fn aplicar(&self, rede: &mut RedeSimulada) {
        todo!("aplicar partições, atraso, descarte e duplicação à rede")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoCenario {
    pub linhas: Vec<String>,
    pub valor_final: Option<(u64, String)>,
    pub aplicacoes: usize,
    pub rejeitou_antigo: bool,
    pub rejeitou_sem_quorum: bool,
    pub tokens: Vec<u64>,
}

pub fn executar_cenario() -> Result<ResultadoCenario, String> {
    todo!("rodar o cenário determinístico completo")
}
