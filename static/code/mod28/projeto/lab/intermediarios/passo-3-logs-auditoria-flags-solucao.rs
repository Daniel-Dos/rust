//! Passo 3 do laboratório do Módulo 10: logs correlacionados, redação,
//! auditoria e feature flags com rollout determinístico.
//!
//! Rode com `rustc --edition 2024 --test passo-3-logs-auditoria-flags-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-2-metricas-histogramas-solucao.rs"]
pub mod base2;

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    Debug,
    Info,
    Warn,
    Error,
}

impl Nivel {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub fn bucket(chave: &str) -> u32 {
    let mut z = fnv1a(chave.as_bytes()).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) % 100) as u32
}

fn escapar(valor: &str) -> String {
    valor.replace('\\', "\\\\").replace('"', "\\\"")
}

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
    fn log_redige_sensivel_e_correlaciona_trace() {
        let mut logger = Logger::novo(Nivel::Info);
        logger.log(
            1000,
            Nivel::Info,
            "requisicao.recebida",
            Some("trace-1"),
            Some("span-1"),
            &[("usuario", "u-01"), ("senha", "segredo"), ("cartao", "4111")],
        );
        let linha = &logger.linhas[0];
        assert!(linha.contains("\"trace_id\":\"trace-1\""));
        assert!(linha.contains("\"span_id\":\"span-1\""));
        assert!(linha.contains("\"senha\":\"***\""));
        assert!(linha.contains("\"cartao\":\"***\""));
        assert!(linha.contains("\"usuario\":\"u-01\""));
        assert!(!linha.contains("segredo"));
    }

    #[test]
    fn logger_respeita_nivel_minimo() {
        let mut logger = Logger::novo(Nivel::Warn);
        logger.log(1, Nivel::Debug, "debug", None, None, &[]);
        logger.log(2, Nivel::Info, "info", None, None, &[]);
        logger.log(3, Nivel::Warn, "warn", None, None, &[]);
        assert_eq!(logger.linhas.len(), 1);
        assert_eq!(logger.descartados, 2);
        assert!(logger.linhas[0].contains("\"nivel\":\"WARN\""));
    }

    #[test]
    fn auditoria_fica_separada_dos_logs() {
        let mut auditoria = Auditoria::nova();
        auditoria.registrar(10, "u-01", "alterar_flag", "flag:checkout", "ok");
        auditoria.registrar(20, "admin", "criar_snapshot", "snapshot:4", "ok");
        assert_eq!(auditoria.linhas.len(), 2);
        assert!(auditoria.linhas[0].contains("\"ator\":\"u-01\""));
        assert!(auditoria.linhas[0].contains("\"acao\":\"alterar_flag\""));
        assert!(auditoria.linhas[1].contains("\"recurso\":\"snapshot:4\""));
    }

    #[test]
    fn rollout_e_deterministico_e_respeita_percentual() {
        let zero = FeatureFlags::novo("flag", 0);
        assert_eq!(zero.decisao("u-01"), (false, OrigemFlag::ForaDoRollout));
        let cem = FeatureFlags::novo("flag", 100);
        assert_eq!(cem.decisao("u-01"), (true, OrigemFlag::Rollout));
        let vinte = FeatureFlags::novo("checkout_novo", 20);
        let primeira = vinte.decisao("u-01");
        let segunda = vinte.decisao("u-01");
        assert_eq!(primeira, segunda);
        let usuarios = ["u-01", "u-02", "u-03", "u-04", "u-05", "u-06"];
        let ativos: BTreeSet<&str> = usuarios
            .iter()
            .copied()
            .filter(|u| vinte.decisao(u).0)
            .collect();
        assert!(!ativos.is_empty());
        assert!(ativos.len() < usuarios.len());
    }

    #[test]
    fn override_e_kill_switch_tem_prioridade() {
        let mut flags = FeatureFlags::novo("checkout_novo", 0);
        flags.override_usuario("u-05", true);
        assert_eq!(flags.decisao("u-05"), (true, OrigemFlag::Override));
        assert_eq!(flags.decisao("u-01").0, false);
        flags.kill_switch();
        assert_eq!(flags.decisao("u-05"), (false, OrigemFlag::KillSwitch));
        assert_eq!(flags.decisao("u-01"), (false, OrigemFlag::KillSwitch));
    }
}
