// TODO: implemente operação de serviço e experimento de caos.
//
// Tarefas:
// 1. Reuse o passo 3 via `#[path]` para manter os testes anteriores.
// 2. Implemente Estado, Modo, Operacao, Motivo e Dependencia; Servico com
//    iniciar, liveness, readiness, dependencia, degradar_para_somente_leitura,
//    normalizar, definir_carga, aceitar, iniciar_drenagem e finalizar.
// 3. readiness exige estado Pronto e dependências obrigatórias saudáveis;
//    liveness é falsa só em Encerrado; dependência opcional gera Degradado;
//    obrigatória fora gera Indisponivel; carga cheia gera Sobrecarga.
// 4. Implemente CenarioCaos, ResultadoCaos, simular_caos determinístico com
//    p95, taxa de erro, SLO, burn_rate e fallback de leituras, além de
//    acao_por_burn_rate.
// 5. Teste ciclo de vida, dependência opcional, somente leitura, carga,
//    caos de latência e caos de erro com fallback, e ações por burn rate.

#![allow(dead_code, unused_variables)]

#[path = "passo-3-logs-auditoria-flags-inicial.rs"]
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
        todo!("criar serviço Iniciando com storage obrigatório e cache opcional")
    }

    pub fn recalcular_modo(&mut self) {
        todo!("definir Normal, Degradado ou Indisponivel conforme dependências")
    }

    pub fn iniciar(&mut self) -> bool {
        todo!("recalcular modo e ir para Pronto se possível")
    }

    pub fn liveness(&self) -> bool {
        todo!("true se não estiver Encerrado")
    }

    pub fn readiness(&self) -> bool {
        todo!("Pronto e dependências obrigatórias saudáveis")
    }

    pub fn dependencia(&mut self, nome: &str, saudavel: bool) {
        todo!("atualizar dependência e recalcular modo")
    }

    pub fn degradar_para_somente_leitura(&mut self) {
        todo!("mudar modo para SomenteLeitura")
    }

    pub fn normalizar(&mut self) {
        todo!("recalcular modo normal")
    }

    pub fn definir_carga(&mut self, em_voo: usize) {
        todo!("guardar requisições em voo")
    }

    pub fn aceitar(&self, operacao: Operacao) -> Result<(), Motivo> {
        todo!("checar estado, carga e modo antes de aceitar")
    }

    pub fn iniciar_drenagem(&mut self) {
        todo!("mudar estado para Drenando")
    }

    pub fn finalizar(&mut self) -> bool {
        todo!("encerrar somente quando Drenando e em_voo == 0")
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

pub fn acao_por_burn_rate(burn_rate: f64) -> &'static str {
    todo!("classificar burn rate em normal, observar, alerta ou incidente")
}

pub fn simular_caos(cenario: &CenarioCaos, seed: u64) -> ResultadoCaos {
    todo!("simular 200 requisições determinísticas e calcular métricas/SLO")
}
