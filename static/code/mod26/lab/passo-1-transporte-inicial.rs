// TODO: implemente o transporte e o relógio simulados do Módulo 08.
//
// Tarefas:
// 1. Implemente RelogioManual com `agora_ms`, `avancar` (sem sleep real).
// 2. Implemente RedeSimulada com fila de envelopes, partição de nós,
//    atraso padrão, descarte e duplicação de mensagens.
// 3. `enviar` deve descartar mensagens quando origem ou destino estão
//    particionados, registrando `descartadas`.
// 4. `entregar_proximas` devolve os envelopes com `entrega_em_ms <= agora`
//    ordenados por `(entrega_em_ms, seq)` e mantém os demais na fila.
// 5. Escreva os testes de atraso, partição, descarte/duplicação e ordem.

#![allow(dead_code, unused_variables)]

use std::collections::BTreeSet;

pub const NOS: usize = 3;
pub const CLIENTE: usize = NOS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct RelogioManual {
    agora_ms: u64,
}

impl RelogioManual {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn agora_ms(&self) -> u64 {
        todo!("devolver o tempo atual em ms")
    }

    pub fn avancar(&mut self, ms: u64) {
        todo!("avançar o relógio em ms")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub seq: u64,
    pub de: usize,
    pub para: usize,
    pub payload: Vec<u8>,
    pub entrega_em_ms: u64,
}

#[derive(Debug, Default)]
pub struct RedeSimulada {
    relogio: RelogioManual,
    seq: u64,
    fila: Vec<Envelope>,
    particionados: BTreeSet<usize>,
    atraso_padrao_ms: u64,
    descartar_proximas: usize,
    duplicar_proximas: usize,
    pub descartadas: usize,
    pub entregues: usize,
}

impl RedeSimulada {
    pub fn nova() -> Self {
        Self::default()
    }

    pub fn agora_ms(&self) -> u64 {
        todo!("delegar para o relógio")
    }

    pub fn avancar(&mut self, ms: u64) {
        todo!("delegar para o relógio")
    }

    pub fn definir_atraso(&mut self, ms: u64) {
        todo!("guardar atraso padrão")
    }

    pub fn particionar(&mut self, no: usize) {
        todo!("marcar o nó como particionado")
    }

    pub fn curar(&mut self, no: usize) {
        todo!("remover o nó da partição")
    }

    pub fn esta_particionado(&self, no: usize) -> bool {
        todo!("consultar se o nó está particionado")
    }

    pub fn descartar_proximas(&mut self, quantidade: usize) {
        todo!("configurar descarte das próximas mensagens")
    }

    pub fn duplicar_proximas(&mut self, quantidade: usize) {
        todo!("configurar duplicação das próximas mensagens")
    }

    pub fn pendentes(&self) -> usize {
        todo!("número de envelopes na fila")
    }

    pub fn enviar(&mut self, de: usize, para: usize, payload: Vec<u8>) {
        todo!("enfileirar o envelope ou descartar conforme partição/falhas")
    }

    pub fn entregar_proximas(&mut self) -> Vec<Envelope> {
        todo!("entregar os envelopes prontos em ordem determinística")
    }
}
