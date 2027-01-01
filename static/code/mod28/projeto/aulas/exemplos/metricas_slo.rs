//! Métricas no estilo Prometheus, histogramas, cardinalidade, RED e SLO.

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct Histograma {
    limites: Vec<u64>,
    baldes: Vec<u64>,
    soma: u64,
    count: u64,
}

impl Histograma {
    fn novo(limites: Vec<u64>) -> Self {
        let mut ordenados = limites;
        ordenados.sort_unstable();
        Self {
            baldes: vec![0; ordenados.len() + 1],
            limites: ordenados,
            soma: 0,
            count: 0,
        }
    }

    fn observar(&mut self, valor: u64) {
        self.count += 1;
        self.soma += valor;
        let posicao = self.limites.partition_point(|limite| valor > *limite);
        self.baldes[posicao] += 1;
    }

    fn quantil_aprox(&self, quantil: f64) -> u64 {
        if self.count == 0 {
            return 0;
        }
        let alvo = (self.count as f64 * quantil).ceil() as u64;
        let mut acumulado = 0;
        for (indice, quantidade) in self.baldes.iter().enumerate() {
            acumulado += quantidade;
            if acumulado >= alvo {
                return self.limites.get(indice).copied().unwrap_or(u64::MAX);
            }
        }
        u64::MAX
    }

    fn expor(&self, nome: &str, saida: &mut String) {
        use std::fmt::Write;
        let mut acumulado = 0;
        for (indice, limite) in self.limites.iter().enumerate() {
            acumulado += self.baldes[indice];
            let _ = writeln!(saida, "{nome}_bucket{{le=\"{limite}\"}} {acumulado}");
        }
        acumulado += self.baldes[self.limites.len()];
        let _ = writeln!(saida, "{nome}_bucket{{le=\"+Inf\"}} {acumulado}");
        let _ = writeln!(saida, "{nome}_sum {}", self.soma);
        let _ = writeln!(saida, "{nome}_count {}", self.count);
    }
}

#[derive(Debug, Clone)]
struct MetricasRed {
    requisicoes: u64,
    erros: u64,
    duracao: Histograma,
}

impl MetricasRed {
    fn nova() -> Self {
        Self {
            requisicoes: 0,
            erros: 0,
            duracao: Histograma::novo(vec![25, 50, 100, 200]),
        }
    }

    fn registrar(&mut self, duracao_ms: u64, erro: bool) {
        self.requisicoes += 1;
        if erro {
            self.erros += 1;
        }
        self.duracao.observar(duracao_ms);
    }

    fn taxa_erro(&self) -> f64 {
        if self.requisicoes == 0 {
            0.0
        } else {
            self.erros as f64 / self.requisicoes as f64
        }
    }
}

#[derive(Debug, Clone)]
struct Slo {
    nome: &'static str,
    objetivo: f64,
}

#[derive(Debug, Clone)]
struct ResultadoSlo {
    permitidos: f64,
    observados: u64,
    burn_rate: f64,
    cumprido: bool,
}

impl Slo {
    fn avaliar(&self, erros: u64, total: u64) -> ResultadoSlo {
        let orcamento = 1.0 - self.objetivo;
        let permitidos = orcamento * total as f64;
        let taxa = if total == 0 {
            0.0
        } else {
            erros as f64 / total as f64
        };
        let burn_rate = if orcamento == 0.0 { 0.0 } else { taxa / orcamento };
        ResultadoSlo {
            permitidos,
            observados: erros,
            burn_rate,
            cumprido: erros as f64 <= permitidos + f64::EPSILON,
        }
    }
}

fn rotulo_seguro(chave: &str) -> bool {
    !matches!(chave, "trace_id" | "usuario_id" | "cpf" | "email")
}

fn main() {
    let mut metricas = MetricasRed::nova();
    for i in 0..100u64 {
        let duracao = if i < 92 {
            10 + (i % 40)
        } else {
            120 + (i - 92)
        };
        let erro = i % 25 == 0;
        metricas.registrar(duracao, erro);
    }

    let taxa = metricas.taxa_erro();
    let p95 = metricas.duracao.quantil_aprox(0.95);
    println!(
        "RED: requisicoes={} erros={} taxa_erro={:.1}% p95_ms={} p50_ms={}",
        metricas.requisicoes,
        metricas.erros,
        taxa * 100.0,
        p95,
        metricas.duracao.quantil_aprox(0.50)
    );

    let slo_disp = Slo {
        nome: "disponibilidade",
        objetivo: 0.99,
    };
    let resultado = slo_disp.avaliar(metricas.erros, metricas.requisicoes);
    println!(
        "SLO {}: erro_permitido={:.1} erros={} burn_rate={:.2} cumprido={}",
        slo_disp.nome,
        resultado.permitidos,
        resultado.observados,
        resultado.burn_rate,
        resultado.cumprido
    );

    let slo_latencia = Slo {
        nome: "latencia_95_abaixo_100ms",
        objetivo: 0.95,
    };
    let abaixo_de_100 = metricas
        .duracao
        .baldes
        .iter()
        .zip(metricas.duracao.limites.iter().chain(std::iter::once(&u64::MAX)))
        .take_while(|(_, limite)| **limite <= 100)
        .map(|(qtd, _)| *qtd)
        .sum::<u64>();
    let resultado_lat = slo_latencia.avaliar(
        metricas.requisicoes - abaixo_de_100,
        metricas.requisicoes,
    );
    println!(
        "SLO {}: abaixo_de_100={} erros_de_latencia={} burn_rate={:.2} cumprido={}",
        slo_latencia.nome,
        abaixo_de_100,
        metricas.requisicoes - abaixo_de_100,
        resultado_lat.burn_rate,
        resultado_lat.cumprido
    );

    let mut series: BTreeMap<String, u64> = BTreeMap::new();
    for rota in ["/sku", "/pedido"] {
        for status in ["200", "500"] {
            *series
                .entry(format!("metodo=GET,rota={rota},status={status}"))
                .or_insert(0) += 1;
        }
    }
    println!(
        "cardinalidade: series_seguras={} trace_id_seguro={} usuario_id_seguro={}",
        series.len(),
        rotulo_seguro("trace_id"),
        rotulo_seguro("usuario_id")
    );

    let mut exposicao = String::new();
    exposicao.push_str("# HELP http_requisicoes_total Total de requisicoes\n");
    exposicao.push_str("# TYPE http_requisicoes_total counter\n");
    exposicao.push_str(&format!(
        "http_requisicoes_total {}\n",
        metricas.requisicoes
    ));
    exposicao.push_str("# HELP http_erros_total Total de erros\n");
    exposicao.push_str("# TYPE http_erros_total counter\n");
    exposicao.push_str(&format!("http_erros_total {}\n", metricas.erros));
    exposicao.push_str("# HELP http_duracao_ms Duracao das requisicoes em ms\n");
    exposicao.push_str("# TYPE http_duracao_ms histogram\n");
    metricas.duracao.expor("http_duracao_ms", &mut exposicao);
    print!("{exposicao}");
}
