//! Passo 1 do laboratório do Módulo 10: tracing, spans, contexto W3C
//! traceparent, propagação e amostragem determinística.
//!
//! Rode com `rustc --edition 2024 --test passo-1-tracing-w3c-solucao.rs`.

#![allow(dead_code)]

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

pub fn bytes_para_hex(bytes: &[u8]) -> String {
    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

fn de_hex(hex: &str) -> Result<Vec<u8>, ErroTraceContext> {
    if hex.len() % 2 != 0 {
        return Err(ErroTraceContext::FormatoInvalido);
    }
    let mut saida = Vec::with_capacity(hex.len() / 2);
    for par in hex.as_bytes().chunks_exact(2) {
        if par[0].is_ascii_uppercase() || par[1].is_ascii_uppercase() {
            return Err(ErroTraceContext::FormatoInvalido);
        }
        let a = (par[0] as char)
            .to_digit(16)
            .ok_or(ErroTraceContext::FormatoInvalido)?;
        let b = (par[1] as char)
            .to_digit(16)
            .ok_or(ErroTraceContext::FormatoInvalido)?;
        saida.push(((a << 4) | b) as u8);
    }
    Ok(saida)
}

impl TraceId {
    pub fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        let bytes = de_hex(valor)?;
        if bytes.len() != 16 || bytes.iter().all(|&b| b == 0) {
            return Err(ErroTraceContext::TraceIdInvalido);
        }
        let mut id = [0u8; 16];
        id.copy_from_slice(&bytes);
        Ok(Self(id))
    }

    pub fn hex(self) -> String {
        bytes_para_hex(&self.0)
    }

    pub fn numero(self) -> u64 {
        u64::from_be_bytes(self.0[..8].try_into().expect("8 bytes"))
    }
}

impl SpanId {
    pub fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        let bytes = de_hex(valor)?;
        if bytes.len() != 8 || bytes.iter().all(|&b| b == 0) {
            return Err(ErroTraceContext::SpanIdInvalido);
        }
        let mut id = [0u8; 8];
        id.copy_from_slice(&bytes);
        Ok(Self(id))
    }

    pub fn hex(self) -> String {
        bytes_para_hex(&self.0)
    }
}

impl TraceContext {
    pub fn novo(trace_id: TraceId, span_id: SpanId, sampled: bool) -> Self {
        Self {
            trace_id,
            span_id,
            sampled,
        }
    }

    pub fn filho(&self, span_id: SpanId) -> Self {
        Self {
            trace_id: self.trace_id,
            span_id,
            sampled: self.sampled,
        }
    }

    pub fn traceparent(&self) -> String {
        format!(
            "00-{}-{}-{}",
            self.trace_id.hex(),
            self.span_id.hex(),
            if self.sampled { "01" } else { "00" }
        )
    }

    pub fn extrair(valor: &str) -> Result<Self, ErroTraceContext> {
        let partes: Vec<&str> = valor.trim().split('-').collect();
        if partes.len() != 4 {
            return Err(ErroTraceContext::FormatoInvalido);
        }
        if partes[0] != "00" {
            return Err(ErroTraceContext::VersaoNaoSuportada(partes[0].to_owned()));
        }
        let trace_id = TraceId::from_hex(partes[1])?;
        let span_id = SpanId::from_hex(partes[2])?;
        let flags = de_hex(partes[3])?;
        if flags.len() != 1 {
            return Err(ErroTraceContext::FlagsInvalidas);
        }
        Ok(Self {
            trace_id,
            span_id,
            sampled: flags[0] & 0x01 != 0,
        })
    }
}

pub struct Amostrador {
    numerador: u32,
    denominador: u32,
}

impl Amostrador {
    pub fn novo(numerador: u32, denominador: u32) -> Self {
        assert!(denominador > 0 && numerador <= denominador);
        Self {
            numerador,
            denominador,
        }
    }

    pub fn decidir(&self, trace_id: TraceId) -> bool {
        (trace_id.numero() % u64::from(self.denominador)) < u64::from(self.numerador)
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
        let span = Span {
            nome: nome.to_owned(),
            contexto,
            duracao_ms,
            status,
            atributos: atributos
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        };
        self.spans.push(span.clone());
        span
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn trace_id() -> TraceId {
        TraceId::from_hex("4bf92f3577b34da6a3ce929d0e0e4736").unwrap()
    }

    fn span_id() -> SpanId {
        SpanId::from_hex("00f067aa0ba902b7").unwrap()
    }

    #[test]
    fn traceparent_ida_e_volta() {
        let contexto = TraceContext::novo(trace_id(), span_id(), true);
        let texto = contexto.traceparent();
        assert_eq!(texto, "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01");
        assert_eq!(TraceContext::extrair(&texto).unwrap(), contexto);
        let nao_amostrado = TraceContext::novo(trace_id(), span_id(), false);
        assert_eq!(
            TraceContext::extrair(&nao_amostrado.traceparent()).unwrap(),
            nao_amostrado
        );
    }

    #[test]
    fn traceparent_invalido_e_recusado() {
        assert_eq!(
            TraceContext::extrair("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7"),
            Err(ErroTraceContext::FormatoInvalido)
        );
        assert_eq!(
            TraceContext::extrair("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"),
            Err(ErroTraceContext::VersaoNaoSuportada("01".to_owned()))
        );
        assert_eq!(
            TraceId::from_hex("00000000000000000000000000000000"),
            Err(ErroTraceContext::TraceIdInvalido)
        );
        assert_eq!(
            TraceId::from_hex("4BF92F3577B34DA6A3CE929D0E0E4736"),
            Err(ErroTraceContext::FormatoInvalido)
        );
        assert_eq!(
            SpanId::from_hex("0000000000000000"),
            Err(ErroTraceContext::SpanIdInvalido)
        );
    }

    #[test]
    fn filho_herda_trace_e_decisao_de_amostragem() {
        let raiz = TraceContext::novo(trace_id(), span_id(), false);
        let outro = SpanId::from_hex("b7ad6b7169203331").unwrap();
        let filho = raiz.filho(outro);
        assert_eq!(filho.trace_id, raiz.trace_id);
        assert_eq!(filho.sampled, raiz.sampled);
        assert_ne!(filho.span_id, raiz.span_id);
    }

    #[test]
    fn amostrador_deterministico() {
        let id = trace_id();
        let amostrador = Amostrador::novo(1, 2);
        assert_eq!(amostrador.decidir(id), amostrador.decidir(id));
        assert!(!Amostrador::novo(0, 10).decidir(id));
        assert!(Amostrador::novo(10, 10).decidir(id));
    }

    #[test]
    fn spans_formam_arvore_com_atributos() {
        let raiz = TraceContext::novo(trace_id(), span_id(), true);
        let filho_id = SpanId::from_hex("b7ad6b7169203331").unwrap();
        let filho = raiz.filho(filho_id);
        let mut tracer = Tracer::default();
        tracer.registrar("http.request", raiz, 120, Status::Ok, &[("http.method", "GET")]);
        let span = tracer.registrar("db.query", filho, 35, Status::Ok, &[("db.rows", "3")]);
        assert_eq!(tracer.spans.len(), 2);
        assert_eq!(span.contexto.trace_id, raiz.trace_id);
        assert_eq!(span.atributos.get("db.rows").map(String::as_str), Some("3"));
    }
}
