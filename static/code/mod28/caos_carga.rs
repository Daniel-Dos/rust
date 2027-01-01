//! Experimento de caos e carga determinístico com métricas, SLO e orçamento
//! de erro.

#[derive(Debug, Clone)]
struct Cenario {
    nome: &'static str,
    latencia_base_ms: u64,
    jitter_ms: u64,
    latencia_extra_ms: u64,
    percentual_extra: u64,
    erro_percentual: u64,
    fallback_leituras: bool,
}

#[derive(Debug, Clone)]
struct Resultado {
    nome: &'static str,
    requisicoes: u64,
    erros: u64,
    p95_ms: u64,
    disponibilidade: f64,
    latencia_ok: bool,
    disponibilidade_ok: bool,
    burn_rate: f64,
    acao: &'static str,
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

fn acao_por_burn_rate(burn_rate: f64) -> &'static str {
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

fn simular(cenario: &Cenario, seed: u64) -> Resultado {
    let total = 200u64;
    let mut rng = seed;
    let mut erros = 0u64;
    let mut duracoes = Vec::with_capacity(total as usize);
    let periodo_extra = if cenario.percentual_extra == 0 {
        u64::MAX
    } else {
        100 / cenario.percentual_extra
    };

    for i in 0..total {
        rng = xorshift(rng);
        let r_latencia = rng;
        rng = xorshift(rng);
        let r_erro = rng;
        rng = xorshift(rng);
        let r_fallback = rng;

        let mut latencia =
            cenario.latencia_base_ms + (r_latencia % (cenario.jitter_ms + 1));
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

    Resultado {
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

fn imprimir(resultado: &Resultado) {
    println!(
        "{}: req={} erros={} p95_ms={} disponibilidade={:.2}% latencia_slo={} disp_slo={} burn_rate={:.2} acao=\"{}\"",
        resultado.nome,
        resultado.requisicoes,
        resultado.erros,
        resultado.p95_ms,
        resultado.disponibilidade * 100.0,
        resultado.latencia_ok,
        resultado.disponibilidade_ok,
        resultado.burn_rate,
        resultado.acao
    );
}

fn main() {
    let baseline = Cenario {
        nome: "baseline",
        latencia_base_ms: 30,
        jitter_ms: 30,
        latencia_extra_ms: 0,
        percentual_extra: 0,
        erro_percentual: 0,
        fallback_leituras: false,
    };
    let caos_latencia = Cenario {
        nome: "caos_latencia",
        latencia_base_ms: 30,
        jitter_ms: 30,
        latencia_extra_ms: 180,
        percentual_extra: 20,
        erro_percentual: 0,
        fallback_leituras: false,
    };
    let caos_erros_sem_fallback = Cenario {
        nome: "caos_erros_sem_fallback",
        latencia_base_ms: 30,
        jitter_ms: 30,
        latencia_extra_ms: 0,
        percentual_extra: 0,
        erro_percentual: 6,
        fallback_leituras: false,
    };
    let caos_erros_com_fallback = Cenario {
        nome: "caos_erros_com_fallback",
        latencia_base_ms: 30,
        jitter_ms: 30,
        latencia_extra_ms: 0,
        percentual_extra: 0,
        erro_percentual: 6,
        fallback_leituras: true,
    };

    let base = simular(&baseline, 42);
    let latencia = simular(&caos_latencia, 42);
    let erros_sem = simular(&caos_erros_sem_fallback, 42);
    let erros_com = simular(&caos_erros_com_fallback, 42);
    imprimir(&base);
    imprimir(&latencia);
    imprimir(&erros_sem);
    imprimir(&erros_com);
    println!(
        "hipotese_estavel: baseline={} caos_latencia={} caos_erros={}",
        base.latencia_ok && base.disponibilidade_ok,
        latencia.latencia_ok && latencia.disponibilidade_ok,
        erros_com.latencia_ok && erros_com.disponibilidade_ok
    );
    println!(
        "reducao_erros_com_fallback: sem={} com={} diferenca={}",
        erros_sem.erros,
        erros_com.erros,
        erros_sem.erros - erros_com.erros
    );
}
