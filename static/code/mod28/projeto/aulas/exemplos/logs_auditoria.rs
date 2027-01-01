//! Logs estruturados correlacionados com traces, auditoria separada,
//! redação de dados sensíveis e feature flags com rollout determinístico.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Nivel {
    Debug,
    Info,
    Warn,
    Error,
}

impl Nivel {
    fn texto(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn bucket(chave: &str) -> u32 {
    let mut z = fnv1a(chave.as_bytes()).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) % 100) as u32
}

fn escapar(valor: &str) -> String {
    valor.replace('\\', "\\\\").replace('"', "\\\"")
}

fn sanitizar_campo(chave: &str, valor: &str) -> String {
    let chave_minuscula = chave.to_ascii_lowercase();
    let sensivel = ["senha", "token", "cartao", "cpf", "segredo", "secret"]
        .iter()
        .any(|termo| chave_minuscula.contains(termo));
    if sensivel {
        "***".to_owned()
    } else {
        escapar(valor)
    }
}

fn campos_json(campos: &BTreeMap<String, String>) -> String {
    let partes: Vec<String> = campos
        .iter()
        .map(|(chave, valor)| format!("\"{}\":\"{}\"", escapar(chave), valor))
        .collect();
    format!("{{{}}}", partes.join(","))
}

struct Logger {
    nivel_minimo: Nivel,
    linhas: Vec<String>,
    descartados: usize,
}

impl Logger {
    fn novo(nivel_minimo: Nivel) -> Self {
        Self {
            nivel_minimo,
            linhas: Vec::new(),
            descartados: 0,
        }
    }

    fn log(
        &mut self,
        ts: u64,
        nivel: Nivel,
        evento: &str,
        trace_id: Option<&str>,
        span_id: Option<&str>,
        campos: &[(&str, &str)],
    ) {
        if nivel < self.nivel_minimo {
            self.descartados += 1;
            return;
        }
        let campos: BTreeMap<String, String> = campos
            .iter()
            .map(|(chave, valor)| ((*chave).to_owned(), sanitizar_campo(chave, valor)))
            .collect();
        let mut partes = vec![
            format!("\"ts\":{ts}"),
            format!("\"nivel\":\"{}\"", nivel.texto()),
            format!("\"evento\":\"{}\"", escapar(evento)),
        ];
        if let Some(trace) = trace_id {
            partes.push(format!("\"trace_id\":\"{}\"", escapar(trace)));
        }
        if let Some(span) = span_id {
            partes.push(format!("\"span_id\":\"{}\"", escapar(span)));
        }
        partes.push(format!("\"campos\":{}", campos_json(&campos)));
        self.linhas.push(format!("{{{}}}", partes.join(",")));
    }
}

struct Auditoria {
    linhas: Vec<String>,
}

impl Auditoria {
    fn nova() -> Self {
        Self { linhas: Vec::new() }
    }

    fn registrar(&mut self, ts: u64, ator: &str, acao: &str, recurso: &str, resultado: &str) {
        self.linhas.push(format!(
            "{{\"ts\":{ts},\"ator\":\"{}\",\"acao\":\"{}\",\"recurso\":\"{}\",\"resultado\":\"{}\"}}",
            escapar(ator),
            escapar(acao),
            escapar(recurso),
            escapar(resultado)
        ));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrigemFlag {
    KillSwitch,
    Override,
    Rollout,
    ForaDoRollout,
}

struct FeatureFlags {
    nome: &'static str,
    percentual: u32,
    habilitado_geral: bool,
    overrides: BTreeMap<String, bool>,
}

impl FeatureFlags {
    fn novo(nome: &'static str, percentual: u32) -> Self {
        Self {
            nome,
            percentual: percentual.min(100),
            habilitado_geral: true,
            overrides: BTreeMap::new(),
        }
    }

    fn override_usuario(&mut self, usuario: &str, valor: bool) {
        self.overrides.insert(usuario.to_owned(), valor);
    }

    fn kill_switch(&mut self) {
        self.habilitado_geral = false;
    }

    fn decisao(&self, usuario: &str) -> (bool, OrigemFlag) {
        if !self.habilitado_geral {
            return (false, OrigemFlag::KillSwitch);
        }
        if let Some(valor) = self.overrides.get(usuario) {
            return (*valor, OrigemFlag::Override);
        }
        let chave = format!("{}:{}", self.nome, usuario);
        if bucket(&chave) < self.percentual {
            (true, OrigemFlag::Rollout)
        } else {
            (false, OrigemFlag::ForaDoRollout)
        }
    }
}

fn main() {
    let trace_id = "4bf92f3577b34da6a3ce929d0e0e4736";
    let span_id = "b7ad6b7169203331";
    let mut logger = Logger::novo(Nivel::Info);
    logger.log(
        1000,
        Nivel::Info,
        "requisicao.recebida",
        Some(trace_id),
        Some(span_id),
        &[
            ("usuario", "u-01"),
            ("rota", "/pedidos"),
            ("senha", "segredo-visivel"),
            ("cartao", "4111-1111-1111-1111"),
        ],
    );
    logger.log(
        1005,
        Nivel::Warn,
        "dependencia.lenta",
        Some(trace_id),
        Some(span_id),
        &[("dependencia", "cache"), ("atraso_ms", "180")],
    );
    logger.log(
        1010,
        Nivel::Error,
        "dependencia.falhou",
        Some(trace_id),
        Some(span_id),
        &[("dependencia", "storage"), ("erro", "timeout")],
    );
    logger.log(1006, Nivel::Debug, "cache.miss", Some(trace_id), None, &[]);

    for linha in &logger.linhas {
        println!("log: {linha}");
    }
    println!(
        "logs_emitidos={} descartados_por_nivel={}",
        logger.linhas.len(),
        logger.descartados
    );

    let mut auditoria = Auditoria::nova();
    auditoria.registrar(1001, "u-01", "alterar_flag", "flag:checkout_novo", "ok");
    auditoria.registrar(1050, "admin", "criar_snapshot", "snapshot:4", "ok");
    for linha in &auditoria.linhas {
        println!("auditoria: {linha}");
    }
    println!("eventos_auditoria={}", auditoria.linhas.len());

    let mut flags = FeatureFlags::novo("checkout_novo", 20);
    let usuarios = ["u-01", "u-02", "u-03", "u-04", "u-05", "u-06"];
    let habilitados: BTreeSet<&str> = usuarios
        .iter()
        .copied()
        .filter(|usuario| flags.decisao(usuario).0)
        .collect();
    let decisoes: Vec<(&str, bool, OrigemFlag)> = usuarios
        .iter()
        .map(|usuario| {
            let (ativo, origem) = flags.decisao(usuario);
            (*usuario, ativo, origem)
        })
        .collect();
    println!("rollout_20_habilitados={habilitados:?} decisoes={decisoes:?}");

    flags.override_usuario("u-05", true);
    println!("override_u_05={:?}", flags.decisao("u-05"));
    flags.kill_switch();
    println!("kill_switch_u_01={:?}", flags.decisao("u-01"));
}
