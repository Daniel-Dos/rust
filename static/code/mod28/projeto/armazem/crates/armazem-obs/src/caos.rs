//! Experimento de caos e carga determinístico com SLO e burn rate.

#[derive(Debug, Clone)]
pub struct CenarioCaos {
    pub nome: &'static str,
    pub latencia_base_ms: u64,
    pub jitter_ms: u64,
    pub latencia_extra_ms: u64,
    pub percentual_extra: u64,
    pub erro_percentual: u64,
    pub fallback_leituras: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoCaos {
    pub nome: &'static str,
    pub requisicoes: u64,
    pub erros: u64,
    pub p95_ms: u64,
    pub disponibilidade: f64,
    pub latencia_ok: bool,
    pub disponibilidade_ok: bool,
    pub burn_rate: f64,
    pub acao: &'static str,
}

fn xorshift(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

fn p95(duracoes: &mut [u64]) -> u64 {
    duracoes.sort_unstable();
    let indice = ((duracoes.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(duracoes.len() - 1);
    duracoes[indice]
}

#[must_use]
pub fn acao_por_burn_rate(burn_rate: f64) -> &'static str {
    if burn_rate > 14.4 {
        "incidente: abrir runbook e conter falha"
    } else if burn_rate > 6.0 {
        "alerta: investigar e aplicar mitigacao"
    } else if burn_rate > 1.0 {
        "observar: orcamento de erro sendo consumido"
    } else {
        "normal"
    }
}

#[must_use]
pub fn simular_caos(cenario: &CenarioCaos, seed: u64) -> ResultadoCaos {
    let total = 200u64;
    let mut rng = seed;
    let mut erros = 0u64;
    let mut duracoes = Vec::with_capacity(total as usize);
    let periodo_extra = 100u64
        .checked_div(cenario.percentual_extra)
        .unwrap_or(u64::MAX);
    for i in 0..total {
        rng = xorshift(rng);
        let r_latencia = rng;
        rng = xorshift(rng);
        let r_erro = rng;
        rng = xorshift(rng);
        let r_fallback = rng;
        let mut latencia = cenario.latencia_base_ms + (r_latencia % (cenario.jitter_ms + 1));
        if i % periodo_extra == 0 {
            latencia += cenario.latencia_extra_ms;
        }
        let mut erro = (r_erro % 100) < cenario.erro_percentual;
        let leitura = i % 2 == 0;
        if erro && cenario.fallback_leituras && leitura {
            erro = false;
            latencia = 35 + (r_fallback % 20);
        }
        if erro {
            erros += 1;
        }
        duracoes.push(latencia);
    }
    let p95_ms = p95(&mut duracoes);
    let disponibilidade = (total - erros) as f64 / total as f64;
    let erro_permitido = (1.0 - 0.99) * total as f64;
    let burn_rate = if erro_permitido == 0.0 {
        0.0
    } else {
        erros as f64 / erro_permitido
    };
    let latencia_ok = p95_ms <= 200;
    let disponibilidade_ok = erros as f64 <= erro_permitido;
    ResultadoCaos {
        nome: cenario.nome,
        requisicoes: total,
        erros,
        p95_ms,
        disponibilidade,
        latencia_ok,
        disponibilidade_ok,
        burn_rate,
        acao: acao_por_burn_rate(burn_rate),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caos_de_latencia_quebra_hipotese() {
        let baseline = CenarioCaos {
            nome: "baseline",
            latencia_base_ms: 30,
            jitter_ms: 30,
            latencia_extra_ms: 0,
            percentual_extra: 0,
            erro_percentual: 0,
            fallback_leituras: false,
        };
        let caos = CenarioCaos {
            nome: "caos_latencia",
            latencia_base_ms: 30,
            jitter_ms: 30,
            latencia_extra_ms: 180,
            percentual_extra: 20,
            erro_percentual: 0,
            fallback_leituras: false,
        };
        let base = simular_caos(&baseline, 42);
        let latencia = simular_caos(&caos, 42);
        assert!(base.latencia_ok && base.disponibilidade_ok);
        assert!(latencia.p95_ms > base.p95_ms);
        assert!(!latencia.latencia_ok);
    }

    #[test]
    fn fallback_reduz_erros() {
        let sem = CenarioCaos {
            nome: "sem",
            latencia_base_ms: 30,
            jitter_ms: 30,
            latencia_extra_ms: 0,
            percentual_extra: 0,
            erro_percentual: 6,
            fallback_leituras: false,
        };
        let com = CenarioCaos {
            nome: "com",
            latencia_base_ms: 30,
            jitter_ms: 30,
            latencia_extra_ms: 0,
            percentual_extra: 0,
            erro_percentual: 6,
            fallback_leituras: true,
        };
        let a = simular_caos(&sem, 42);
        let b = simular_caos(&com, 42);
        assert_eq!(a.erros, 18);
        assert_eq!(b.erros, 8);
        assert!(b.burn_rate < a.burn_rate);
    }

    #[test]
    fn burn_rate_define_acao() {
        assert_eq!(acao_por_burn_rate(0.0), "normal");
        assert_eq!(
            acao_por_burn_rate(8.0),
            "alerta: investigar e aplicar mitigacao"
        );
    }
}
