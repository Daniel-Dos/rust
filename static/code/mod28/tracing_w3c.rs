//! Rastreamento distribuído: trace, spans, contexto W3C traceparent,
//! propagação e decisão de amostragem.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TraceId([u8; 16]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpanId([u8; 8]);

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErroTraceContext {
    FormatoInvalido,
    VersaoNaoSuportada(String),
    TraceIdInvalido,
    SpanIdInvalido,
    FlagsInvalidas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TraceContext {
    trace_id: TraceId,
    span_id: SpanId,
    sampled: bool,
}

fn hex_bytes(bytes: &[u8]) -> String {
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
    let bytes = hex.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len() / 2);
    for par in bytes.chunks_exact(2) {
        let a = (par[0] as char).to_digit(16).ok_or(ErroTraceContext::FormatoInvalido)?;
        let b = (par[1] as char).to_digit(16).ok_or(ErroTraceContext::FormatoInvalido)?;
        if par[0].is_ascii_uppercase() || par[1].is_ascii_uppercase() {
            return Err(ErroTraceContext::FormatoInvalido);
        }
        saida.push(((a << 4) | b) as u8);
    }
    Ok(saida)
}

impl TraceId {
    fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        let bytes = de_hex(valor)?;
        if bytes.len() != 16 || bytes.iter().all(|&b| b == 0) {
            return Err(ErroTraceContext::TraceIdInvalido);
        }
        let mut id = [0u8; 16];
        id.copy_from_slice(&bytes);
        Ok(Self(id))
    }

    fn hex(self) -> String {
        hex_bytes(&self.0)
    }

    fn numero(self) -> u64 {
        u64::from_be_bytes(self.0[..8].try_into().expect("8 bytes"))
    }
}

impl SpanId {
    fn from_hex(valor: &str) -> Result<Self, ErroTraceContext> {
        let bytes = de_hex(valor)?;
        if bytes.len() != 8 || bytes.iter().all(|&b| b == 0) {
            return Err(ErroTraceContext::SpanIdInvalido);
        }
        let mut id = [0u8; 8];
        id.copy_from_slice(&bytes);
        Ok(Self(id))
    }

    fn hex(self) -> String {
        hex_bytes(&self.0)
    }
}

impl TraceContext {
    fn novo(trace_id: TraceId, span_id: SpanId, sampled: bool) -> Self {
        Self {
            trace_id,
            span_id,
            sampled,
        }
    }

    fn filho(&self, span_id: SpanId) -> Self {
        Self {
            trace_id: self.trace_id,
            span_id,
            sampled: self.sampled,
        }
    }

    fn traceparent(&self) -> String {
        format!(
            "00-{}-{}-{}",
            self.trace_id.hex(),
            self.span_id.hex(),
            if self.sampled { "01" } else { "00" }
        )
    }

    fn extrair(valor: &str) -> Result<Self, ErroTraceContext> {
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

struct Amostrador {
    numerador: u32,
    denominador: u32,
}

impl Amostrador {
    fn novo(numerador: u32, denominador: u32) -> Self {
        assert!(denominador > 0 && numerador <= denominador);
        Self {
            numerador,
            denominador,
        }
    }

    fn decidir(&self, trace_id: TraceId) -> bool {
        (trace_id.numero() % u64::from(self.denominador)) < u64::from(self.numerador)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Status {
    Ok,
    Erro,
}

#[derive(Debug, Clone)]
struct Span {
    nome: String,
    contexto: TraceContext,
    duracao_ms: u64,
    status: Status,
    atributos: BTreeMap<String, String>,
}

#[derive(Default)]
struct Tracer {
    spans: Vec<Span>,
}

impl Tracer {
    fn registrar(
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

fn main() {
    let trace_id = TraceId::from_hex("4bf92f3577b34da6a3ce929d0e0e4736").expect("trace id");
    let raiz_id = SpanId::from_hex("00f067aa0ba902b7").expect("span raiz");
    let filho_id = SpanId::from_hex("b7ad6b7169203331").expect("span filho");

    let raiz = TraceContext::novo(trace_id, raiz_id, true);
    let filho = raiz.filho(filho_id);
    println!("trace_id={}", trace_id.hex());
    println!("traceparent_raiz={}", raiz.traceparent());
    println!("traceparent_filho={}", filho.traceparent());

    let extraido = TraceContext::extrair(&filho.traceparent()).expect("extrair");
    println!("contexto_extraido_igual={}", extraido == filho);

    let mut tracer = Tracer::default();
    tracer.registrar(
        "http.request",
        raiz,
        120,
        Status::Ok,
        &[("http.method", "GET"), ("http.route", "/sku/{id}")],
    );
    let span_filho = tracer.registrar(
        "db.query",
        filho,
        35,
        Status::Ok,
        &[("db.system", "postgres"), ("db.rows", "3")],
    );
    let erro_id = SpanId::from_hex("b7ad6b7169203332").expect("span erro");
    let contexto_erro = raiz.filho(erro_id);
    let span_erro = tracer.registrar(
        "cache.get",
        contexto_erro,
        8,
        Status::Erro,
        &[("cache.hit", "false")],
    );
    println!(
        "spans={} arvore={} -> {}",
        tracer.spans.len(),
        tracer.spans[0].contexto.span_id.hex(),
        span_filho.contexto.span_id.hex()
    );
    println!(
        "span_erro: nome={} duracao_ms={} status={:?}",
        span_erro.nome, span_erro.duracao_ms, span_erro.status
    );
    println!(
        "span_filho: nome={} duracao_ms={} status={:?} atributos={:?}",
        span_filho.nome, span_filho.duracao_ms, span_filho.status, span_filho.atributos
    );

    let amostrador = Amostrador::novo(1, 2);
    let decidido = amostrador.decidir(trace_id);
    println!(
        "amostragem: raiz_sampled={} decisao_1_em_2={} filho_herdou={}",
        raiz.sampled, decidido, filho.sampled
    );

    let nao_amostrado = TraceContext::novo(trace_id, raiz_id, false);
    let filho_nao_amostrado = nao_amostrado.filho(filho_id);
    println!(
        "flags: traceparent_nao_amostrado={} filho_sampled={}",
        nao_amostrado.traceparent(),
        filho_nao_amostrado.sampled
    );

    println!(
        "traceparent_sem_flags={:?}",
        TraceContext::extrair("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7")
    );
    println!(
        "versao_nao_suportada={:?}",
        TraceContext::extrair("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01")
    );
    println!(
        "trace_id_zero={:?}",
        TraceId::from_hex("00000000000000000000000000000000")
    );
}
