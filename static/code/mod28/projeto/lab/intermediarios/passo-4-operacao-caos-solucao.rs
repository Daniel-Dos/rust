//! Passo 4 do laboratório do Módulo 10: operação (liveness, readiness,
//! degradação, carga e drain) e experimento de caos com SLO.
//!
//! Rode com `rustc --edition 2024 --test passo-4-operacao-caos-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-3-logs-auditoria-flags-solucao.rs"]
pub mod base3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Iniciando,
    Pronto,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modo {
    Normal,
    Degradado,
    SomenteLeitura,
    Indisponivel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operacao {
    Leitura,
    Escrita,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    AindaNaoPronto,
    Indisponivel,
    SomenteLeitura,
    Sobrecarga,
    Drenando,
    Encerrado,
}

#[derive(Debug, Clone)]
pub struct Dependencia {
    pub nome: &'static str,
    pub obrigatoria: bool,
    pub saudavel: bool,
}

pub struct Servico {
    pub estado: Estado,
    pub dependencias: Vec<Dependencia>,
    pub em_voo: usize,
    pub capacidade: usize,
    pub modo: Modo,
}

impl Servico {
    pub fn novo(capacidade: usize) -> Self {
        Self {
            estado: Estado::Iniciando,
            dependencias: vec![
                Dependencia {
                    nome: "storage",
                    obrigatoria: true,
                    saudavel: true,
                },
                Dependencia {
                    nome: "cache",
                    obrigatoria: false,
                    saudavel: true,
                },
            ],
            em_voo: 0,
            capacidade: capacidade.max(1),
            modo: Modo::Normal,
        }
    }

    pub fn recalcular_modo(&mut self) {
        let storage_ok = self
            .dependencias
            .iter()
            .filter(|d| d.obrigatoria)
            .all(|d| d.saudavel);
        let cache_ok = self
            .dependencias
            .iter()
            .filter(|d| !d.obrigatoria)
            .all(|d| d.saudavel);
        self.modo = if !storage_ok {
            Modo::Indisponivel
        } else if !cache_ok {
            Modo::Degradado
        } else {
            Modo::Normal
        };
    }

    pub fn iniciar(&mut self) -> bool {
        self.recalcular_modo();
        if self.modo == Modo::Indisponivel {
            false
        } else {
            self.estado = Estado::Pronto;
            true
        }
    }

    pub fn liveness(&self) -> bool {
        !matches!(self.estado, Estado::Encerrado)
    }

    pub fn readiness(&self) -> bool {
        if self.estado != Estado::Pronto {
            return false;
        }
        self.dependencias
            .iter()
            .filter(|d| d.obrigatoria)
            .all(|d| d.saudavel)
    }

    pub fn dependencia(&mut self, nome: &str, saudavel: bool) {
        for dep in &mut self.dependencias {
            if dep.nome == nome {
                dep.saudavel = saudavel;
            }
        }
        self.recalcular_modo();
    }

    pub fn degradar_para_somente_leitura(&mut self) {
        self.modo = Modo::SomenteLeitura;
    }

    pub fn normalizar(&mut self) {
        self.recalcular_modo();
    }

    pub fn definir_carga(&mut self, em_voo: usize) {
        self.em_voo = em_voo;
    }

    pub fn aceitar(&self, operacao: Operacao) -> Result<(), Motivo> {
        if self.estado == Estado::Encerrado {
            return Err(Motivo::Encerrado);
        }
        if self.estado == Estado::Drenando {
            return Err(Motivo::Drenando);
        }
        if self.estado != Estado::Pronto {
            return Err(Motivo::AindaNaoPronto);
        }
        if self.em_voo >= self.capacidade {
            return Err(Motivo::Sobrecarga);
        }
        match (self.modo, operacao) {
            (Modo::Indisponivel, _) => Err(Motivo::Indisponivel),
            (Modo::SomenteLeitura, Operacao::Escrita) => Err(Motivo::SomenteLeitura),
            _ => Ok(()),
        }
    }

    pub fn iniciar_drenagem(&mut self) {
        self.estado = Estado::Drenando;
    }

    pub fn finalizar(&mut self) -> bool {
        if self.estado == Estado::Drenando && self.em_voo == 0 {
            self.estado = Estado::Encerrado;
            true
        } else {
            false
        }
    }
}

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

pub fn simular_caos(cenario: &CenarioCaos, seed: u64) -> ResultadoCaos {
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
    fn servico_ciclo_de_vida() {
        let mut servico = Servico::novo(10);
        assert_eq!(servico.estado, Estado::Iniciando);
        assert!(servico.liveness());
        assert!(!servico.readiness());
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::AindaNaoPronto));
        assert!(servico.iniciar());
        assert_eq!(servico.estado, Estado::Pronto);
        assert!(servico.readiness());
        servico.iniciar_drenagem();
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Drenando));
        servico.definir_carga(1);
        assert!(!servico.finalizar());
        servico.definir_carga(0);
        assert!(servico.finalizar());
        assert_eq!(servico.estado, Estado::Encerrado);
        assert!(!servico.liveness());
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Encerrado));
    }

    #[test]
    fn dependencia_opcional_degrada_sem_derrubar_readiness() {
        let mut servico = Servico::novo(10);
        servico.iniciar();
        servico.dependencia("cache", false);
        assert_eq!(servico.modo, Modo::Degradado);
        assert!(servico.readiness());
        assert_eq!(servico.aceitar(Operacao::Leitura), Ok(()));
        assert_eq!(servico.aceitar(Operacao::Escrita), Ok(()));
        servico.dependencia("storage", false);
        assert_eq!(servico.modo, Modo::Indisponivel);
        assert!(!servico.readiness());
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Indisponivel));
        servico.dependencia("storage", true);
        servico.dependencia("cache", true);
        assert_eq!(servico.modo, Modo::Normal);
        assert!(servico.readiness());
    }

    #[test]
    fn somente_leitura_rejeita_escrita_e_normalizar_restaura() {
        let mut servico = Servico::novo(10);
        servico.iniciar();
        servico.degradar_para_somente_leitura();
        assert_eq!(servico.aceitar(Operacao::Leitura), Ok(()));
        assert_eq!(servico.aceitar(Operacao::Escrita), Err(Motivo::SomenteLeitura));
        servico.normalizar();
        assert_eq!(servico.modo, Modo::Normal);
        assert_eq!(servico.aceitar(Operacao::Escrita), Ok(()));
    }

    #[test]
    fn carga_acima_da_capacidade_recusa_novas_requisicoes() {
        let mut servico = Servico::novo(2);
        servico.iniciar();
        servico.definir_carga(1);
        assert_eq!(servico.aceitar(Operacao::Leitura), Ok(()));
        servico.definir_carga(2);
        assert_eq!(servico.aceitar(Operacao::Leitura), Err(Motivo::Sobrecarga));
        assert_eq!(servico.aceitar(Operacao::Escrita), Err(Motivo::Sobrecarga));
    }

    #[test]
    fn caos_de_latencia_quebra_hipotese_de_latencia() {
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
    fn fallback_reduz_erros_mas_nao_esconde_slo() {
        let sem = CenarioCaos {
            nome: "sem_fallback",
            latencia_base_ms: 30,
            jitter_ms: 30,
            latencia_extra_ms: 0,
            percentual_extra: 0,
            erro_percentual: 6,
            fallback_leituras: false,
        };
        let com = CenarioCaos {
            nome: "com_fallback",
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
        assert!(b.erros < a.erros);
        assert!(b.burn_rate < a.burn_rate);
        assert!(!b.disponibilidade_ok);
    }

    #[test]
    fn burn_rate_define_acao_do_runbook() {
        assert_eq!(acao_por_burn_rate(0.0), "normal");
        assert_eq!(
            acao_por_burn_rate(2.0),
            "observar: orcamento de erro sendo consumido"
        );
        assert_eq!(
            acao_por_burn_rate(8.0),
            "alerta: investigar e aplicar mitigacao"
        );
        assert_eq!(
            acao_por_burn_rate(20.0),
            "incidente: abrir runbook e conter falha"
        );
    }
}
