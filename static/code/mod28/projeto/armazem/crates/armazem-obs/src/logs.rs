//! Logs estruturados, auditoria e feature flags determinísticas.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    Debug,
    Info,
    Warn,
    Error,
}

impl Nivel {
    #[must_use]
    pub fn texto(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[must_use]
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[must_use]
pub fn bucket(chave: &str) -> u32 {
    let mut z = fnv1a(chave.as_bytes()).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) % 100) as u32
}

fn escapar(valor: &str) -> String {
    valor.replace('\\', "\\\\").replace('"', "\\\"")
}

#[must_use]
pub fn sanitizar_campo(chave: &str, valor: &str) -> String {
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

pub struct Logger {
    pub nivel_minimo: Nivel,
    pub linhas: Vec<String>,
    pub descartados: usize,
}

impl Logger {
    #[must_use]
    pub fn novo(nivel_minimo: Nivel) -> Self {
        Self {
            nivel_minimo,
            linhas: Vec::new(),
            descartados: 0,
        }
    }

    pub fn log(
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

pub struct Auditoria {
    pub linhas: Vec<String>,
}

impl Auditoria {
    #[must_use]
    pub fn nova() -> Self {
        Self { linhas: Vec::new() }
    }

    pub fn registrar(&mut self, ts: u64, ator: &str, acao: &str, recurso: &str, resultado: &str) {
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
pub enum OrigemFlag {
    KillSwitch,
    Override,
    Rollout,
    ForaDoRollout,
}

pub struct FeatureFlags {
    pub nome: &'static str,
    pub percentual: u32,
    pub habilitado_geral: bool,
    pub overrides: BTreeMap<String, bool>,
}

impl FeatureFlags {
    #[must_use]
    pub fn novo(nome: &'static str, percentual: u32) -> Self {
        Self {
            nome,
            percentual: percentual.min(100),
            habilitado_geral: true,
            overrides: BTreeMap::new(),
        }
    }

    pub fn override_usuario(&mut self, usuario: &str, valor: bool) {
        self.overrides.insert(usuario.to_owned(), valor);
    }

    pub fn kill_switch(&mut self) {
        self.habilitado_geral = false;
    }

    #[must_use]
    pub fn decisao(&self, usuario: &str) -> (bool, OrigemFlag) {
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn log_redige_e_correlaciona() {
        let mut logger = Logger::novo(Nivel::Info);
        logger.log(
            1000,
            Nivel::Info,
            "requisicao.recebida",
            Some("trace-1"),
            Some("span-1"),
            &[
                ("usuario", "u-01"),
                ("senha", "segredo"),
                ("cartao", "4111"),
            ],
        );
        let linha = &logger.linhas[0];
        assert!(linha.contains("\"trace_id\":\"trace-1\""));
        assert!(linha.contains("\"senha\":\"***\""));
        assert!(!linha.contains("segredo"));
    }

    #[test]
    fn logger_filtra_por_nivel() {
        let mut logger = Logger::novo(Nivel::Warn);
        logger.log(1, Nivel::Debug, "d", None, None, &[]);
        logger.log(2, Nivel::Info, "i", None, None, &[]);
        logger.log(3, Nivel::Warn, "w", None, None, &[]);
        assert_eq!(logger.linhas.len(), 1);
        assert_eq!(logger.descartados, 2);
    }

    #[test]
    fn auditoria_e_separada() {
        let mut auditoria = Auditoria::nova();
        auditoria.registrar(10, "u-01", "alterar_flag", "flag:checkout", "ok");
        assert!(auditoria.linhas[0].contains("\"ator\":\"u-01\""));
        assert!(auditoria.linhas[0].contains("\"acao\":\"alterar_flag\""));
    }

    #[test]
    fn rollout_e_deterministico() {
        assert_eq!(
            FeatureFlags::novo("f", 0).decisao("u-01"),
            (false, OrigemFlag::ForaDoRollout)
        );
        assert_eq!(
            FeatureFlags::novo("f", 100).decisao("u-01"),
            (true, OrigemFlag::Rollout)
        );
        let vinte = FeatureFlags::novo("checkout_novo", 20);
        assert_eq!(vinte.decisao("u-01"), vinte.decisao("u-01"));
    }

    #[test]
    fn override_e_kill_switch() {
        let mut flags = FeatureFlags::novo("checkout_novo", 0);
        flags.override_usuario("u-05", true);
        assert_eq!(flags.decisao("u-05"), (true, OrigemFlag::Override));
        flags.kill_switch();
        assert_eq!(flags.decisao("u-05"), (false, OrigemFlag::KillSwitch));
    }
}
