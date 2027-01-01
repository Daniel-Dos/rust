//! Passo 2 do laboratório do Módulo 10: métricas, histogramas, RED,
//! cardinalidade e SLO.
//!
//! Rode com `rustc --edition 2024 --test passo-2-metricas-histogramas-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-1-tracing-w3c-solucao.rs"]
pub mod base;

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Histograma {
    pub limites: Vec<u64>,
    pub baldes: Vec<u64>,
    pub soma: u64,
    pub count: u64,
}

impl Histograma {
    pub fn novo(mut limites: Vec<u64>) -> Self {
        limites.sort_unstable();
        Self {
            baldes: vec![0; limites.len() + 1],
            limites,
            soma: 0,
            count: 0,
        }
    }

    pub fn observar(&mut self, valor: u64) {
        self.count += 1;
        self.soma += valor;
        let posicao = self.limites.partition_point(|limite| valor > *limite);
        self.baldes[posicao] += 1;
    }

    pub fn quantil_aprox(&self, quantil: f64) -> u64 {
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

    pub fn abaixo_ou_igual(&self, limite: u64) -> u64 {
        let mut acumulado = 0;
        for (indice, valor) in self.limites.iter().enumerate() {
            if *valor <= limite {
                acumulado += self.baldes[indice];
            }
        }
        if self.limites.last().is_some_and(|ultimo| limite >= *ultimo) {
            acumulado += self.baldes[self.limites.len()];
        }
        acumulado
    }

    pub fn expor(&self, nome: &str, saida: &mut String) {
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
pub struct MetricasRed {
    pub requisicoes: u64,
    pub erros: u64,
    pub duracao: Histograma,
}

impl MetricasRed {
    pub fn nova() -> Self {
        Self {
            requisicoes: 0,
            erros: 0,
            duracao: Histograma::novo(vec![25, 50, 100, 200]),
        }
    }

    pub fn registrar(&mut self, duracao_ms: u64, erro: bool) {
        self.requisicoes += 1;
        if erro {
            self.erros += 1;
        }
        self.duracao.observar(duracao_ms);
    }

    pub fn taxa_erro(&self) -> f64 {
        if self.requisicoes == 0 {
            0.0
        } else {
            self.erros as f64 / self.requisicoes as f64
        }
    }
}

#[derive(Debug, Clone)]
pub struct Slo {
    pub nome: &'static str,
    pub objetivo: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultadoSlo {
    pub permitidos: f64,
    pub observados: u64,
    pub burn_rate: f64,
    pub cumprido: bool,
}

impl Slo {
    pub fn avaliar(&self, violacoes: u64, total: u64) -> ResultadoSlo {
        let orcamento = 1.0 - self.objetivo;
        let permitidos = orcamento * total as f64;
        let taxa = if total == 0 {
            0.0
        } else {
            violacoes as f64 / total as f64
        };
        let burn_rate = if orcamento == 0.0 { 0.0 } else { taxa / orcamento };
        ResultadoSlo {
            permitidos,
            observados: violacoes,
            burn_rate,
            cumprido: violacoes as f64 <= permitidos + f64::EPSILON,
        }
    }
}

pub fn rotulo_seguro(chave: &str) -> bool {
    !matches!(chave, "trace_id" | "usuario_id" | "cpf" | "email")
}

pub fn expor_prometheus(metricas: &MetricasRed) -> String {
    use std::fmt::Write;
    let mut saida = String::new();
    saida.push_str("# HELP http_requisicoes_total Total de requisicoes\n");
    saida.push_str("# TYPE http_requisicoes_total counter\n");
    let _ = writeln!(saida, "http_requisicoes_total {}", metricas.requisicoes);
    saida.push_str("# HELP http_erros_total Total de erros\n");
    saida.push_str("# TYPE http_erros_total counter\n");
    let _ = writeln!(saida, "http_erros_total {}", metricas.erros);
    saida.push_str("# HELP http_duracao_ms Duracao das requisicoes em ms\n");
    saida.push_str("# TYPE http_duracao_ms histogram\n");
    metricas.duracao.expor("http_duracao_ms", &mut saida);
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn histograma_conta_baldes_e_quantil() {
        let mut hist = Histograma::novo(vec![25, 50, 100, 200]);
        for valor in [10, 30, 80, 120, 180] {
            hist.observar(valor);
        }
        assert_eq!(hist.count, 5);
        assert_eq!(hist.soma, 420);
        assert_eq!(hist.baldes, vec![1, 1, 1, 2, 0]);
        assert_eq!(hist.quantil_aprox(0.50), 100);
        assert_eq!(hist.quantil_aprox(0.95), 200);
        assert_eq!(hist.abaixo_ou_igual(100), 3);
    }

    #[test]
    fn red_calcula_taxa_e_p95() {
        let mut metricas = MetricasRed::nova();
        for i in 0..100u64 {
            metricas.registrar(if i < 92 { 10 + i % 40 } else { 120 + i - 92 }, i % 25 == 0);
        }
        assert_eq!(metricas.requisicoes, 100);
        assert_eq!(metricas.erros, 4);
        assert!((metricas.taxa_erro() - 0.04).abs() < 1e-9);
        assert_eq!(metricas.duracao.quantil_aprox(0.95), 200);
    }

    #[test]
    fn slo_disponibilidade_calcula_orcamento_e_burn_rate() {
        let slo = Slo {
            nome: "disponibilidade",
            objetivo: 0.99,
        };
        let falha = slo.avaliar(4, 100);
        assert!(!falha.cumprido);
        assert!((falha.burn_rate - 4.0).abs() < 1e-9);
        assert_eq!(falha.observados, 4);
        let dentro = slo.avaliar(1, 100);
        assert!(dentro.cumprido);
        assert!((dentro.burn_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn slo_latencia_usa_contagem_abaixo_do_limite() {
        let mut metricas = MetricasRed::nova();
        for i in 0..100u64 {
            metricas.registrar(if i < 92 { 10 + i % 40 } else { 120 + i - 92 }, false);
        }
        let abaixo = metricas.duracao.abaixo_ou_igual(100);
        assert_eq!(abaixo, 92);
        let slo = Slo {
            nome: "latencia_95_abaixo_100",
            objetivo: 0.95,
        };
        let resultado = slo.avaliar(metricas.requisicoes - abaixo, metricas.requisicoes);
        assert!(!resultado.cumprido);
        assert!((resultado.burn_rate - 1.6).abs() < 1e-9);
    }

    #[test]
    fn prometheus_expoe_histograma_e_rotulos() {
        let mut metricas = MetricasRed::nova();
        metricas.registrar(10, false);
        metricas.registrar(400, true);
        let texto = expor_prometheus(&metricas);
        assert!(texto.contains("http_requisicoes_total 2"));
        assert!(texto.contains("http_duracao_ms_bucket{le=\"25\"} 1"));
        assert!(texto.contains("http_duracao_ms_bucket{le=\"+Inf\"} 2"));
        assert!(texto.contains("http_duracao_ms_sum 410"));
        assert!(texto.contains("http_duracao_ms_count 2"));
        assert!(!rotulo_seguro("trace_id"));
        assert!(!rotulo_seguro("usuario_id"));
        assert!(rotulo_seguro("rota"));
        let mut series: BTreeMap<&str, u64> = BTreeMap::new();
        series.insert("rota=/sku,status=200", 1);
        assert_eq!(series.len(), 1);
    }
}
