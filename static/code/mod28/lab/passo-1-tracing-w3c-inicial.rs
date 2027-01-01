// TODO: implemente tracing, spans, contexto W3C traceparent e amostragem.
//
// Tarefas:
// 1. Implemente TraceId (16 bytes), SpanId (8 bytes), conversão de/para
//    hex lowercase e validação de todos-zero.
// 2. Implemente TraceContext::novo, filho (herda trace e sampled),
//    traceparent (versão 00 com flags 01/00) e extrair (4 partes, versão 00,
//    IDs válidos e flags de 1 byte).
// 3. Implemente Amostrador determinístico por resto do primeiro u64 do
//    trace_id.
// 4. Implemente Span e Tracer::registrar guardando atributos.
// 5. Teste ida e volta, entradas inválidas, herança de filho, amostrador
//    determinístico e árvore de spans.

#![allow(dead_code, unused_variables)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceId(pub [u8; 16]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanId(pub [u8; 8]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroTraceContext {
    FormatoInvalido,
    VersaoNaoSuportada(String),
    TraceIdInvalido,
    SpanIdInvalido,
    FlagsInvalidas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceContext {
    pub trace_id: TraceId,
    pub span_id: SpanId,
    pub sampled: bool,
}

impl TraceId {
    pub fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        todo!("validar 32 hex lowercase, diferentes de zero")
    }

    pub fn hex(self) -> String {
        todo!("formatar 16 bytes em 32 hex lowercase")
    }

    pub fn numero(self) -> u64 {
        todo!("primeiros 8 bytes em big-endian")
    }
}

impl SpanId {
    pub fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        todo!("validar 16 hex lowercase, diferentes de zero")
    }

    pub fn hex(self) -> String {
        todo!("formatar 8 bytes em 16 hex lowercase")
    }
}

impl TraceContext {
    pub fn novo(trace_id: TraceId, span_id: SpanId, sampled: bool) -> Self {
        todo!("montar contexto")
    }

    pub fn filho(&self, span_id: SpanId) -> Self {
        todo!("herdar trace_id e sampled")
    }

    pub fn traceparent(&self) -> String {
        todo!("formatar 00-trace-span-flags")
    }

    pub fn extrair(valor: &str) -> Result<Self, ErroTraceContext> {
        todo!("parsear e validar traceparent")
    }
}

pub struct Amostrador {
    numerador: u32,
    denominador: u32,
}

impl Amostrador {
    pub fn novo(numerador: u32, denominador: u32) -> Self {
        todo!("validar 0 <= numerador <= denominador e denominador > 0")
    }

    pub fn decidir(&self, trace_id: TraceId) -> bool {
        todo!("decisão determinística por trace_id")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Erro,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub nome: String,
    pub contexto: TraceContext,
    pub duracao_ms: u64,
    pub status: Status,
    pub atributos: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Tracer {
    pub spans: Vec<Span>,
}

impl Tracer {
    pub fn registrar(
        &mut self,
        nome: &str,
        contexto: TraceContext,
        duracao_ms: u64,
        status: Status,
        atributos: &[(&str, &str)],
    ) -> Span {
        todo!("criar span, guardar no vetor e devolver clone")
    }
}
