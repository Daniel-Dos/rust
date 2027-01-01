//! Camada de aplicação do `armazem`.
//!
//! A CLI e o servidor não montam mais o armazenamento cada um do seu jeito:
//! ambos usam este serviço, que compõe armazenamento, importação,
//! observabilidade, saúde, feature flags e caos em um único lugar.

use std::fmt;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, MetricasSnapshot, Resultado, Valor};
use armazem_import::Importador;
use armazem_obs::caos::{CenarioCaos, ResultadoCaos, acao_por_burn_rate};
use armazem_obs::logs::{Auditoria, FeatureFlags, Logger, Nivel};
use armazem_obs::metrics::{MetricasRed, Slo, expor_prometheus};
use armazem_obs::operacao::{Estado, Modo, Motivo, Operacao, Servico as EstadoOperacao};
use armazem_obs::trace::{
    ErroTraceContext, Span, SpanId, Status, TraceContext, TraceId, Tracer, bytes_para_hex,
};
use armazem_persist::{Fsync, PerfilWal, Persistente};
use armazem_store::ArmazemSharded;

pub mod cluster;
pub use cluster::{ArmazemReplicado, ClusterRuntime, ConfigCluster, JournalRaft};

/// Onde os dados ficam guardados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModoArmazenamento {
    Memoria,
    Arquivo(String),
    Cluster(ConfigCluster),
}

/// Configuração validada do serviço.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigServico {
    pub modo: ModoArmazenamento,
    pub shards: usize,
    pub capacidade_importacao: usize,
    pub fsync: Fsync,
    pub perfil_wal: PerfilWal,
    pub usar_mmap: bool,
    pub capacidade_requisicoes: usize,
}

impl Default for ConfigServico {
    fn default() -> Self {
        Self {
            modo: ModoArmazenamento::Memoria,
            shards: 8,
            capacidade_importacao: 64,
            fsync: Fsync::Sempre,
            perfil_wal: PerfilWal::Rapido,
            usar_mmap: false,
            capacidade_requisicoes: 1024,
        }
    }
}

#[derive(Debug)]
pub enum ErroServico {
    Configuracao(String),
    Armazem(ErroArmazem),
    Persistencia(String),
}

impl fmt::Display for ErroServico {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuracao(detalhe) => write!(formatter, "configuração inválida: {detalhe}"),
            Self::Armazem(erro) => write!(formatter, "{erro}"),
            Self::Persistencia(detalhe) => write!(formatter, "persistência: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroServico {}

impl From<ErroArmazem> for ErroServico {
    fn from(erro: ErroArmazem) -> Self {
        Self::Armazem(erro)
    }
}

/// Retrato do estado de saúde exposto pela CLI e pelo protocolo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saude {
    pub estado: Estado,
    pub modo: Modo,
    pub liveness: bool,
    pub readiness: bool,
    pub em_voo: usize,
    pub capacidade: usize,
}

/// Estado mutável compartilhado entre o serviço e o decorator `Nucleo`.
struct EstadoObservabilidade {
    metricas_red: MetricasRed,
    tracer: Tracer,
    logger: Logger,
    auditoria: Auditoria,
    flags: FeatureFlags,
    operacao: EstadoOperacao,
    caos: Option<CaosAtivo>,
    contador_trace: u64,
    contador_caos: u64,
    slo: Slo,
}

struct CaosAtivo {
    cenario: CenarioCaos,
    seed: u64,
    duracoes: Vec<u64>,
    erros: u64,
    requisicoes: u64,
}

impl EstadoObservabilidade {
    fn novo(capacidade: usize) -> Self {
        Self {
            metricas_red: MetricasRed::nova(),
            tracer: Tracer::default(),
            logger: Logger::novo(Nivel::Info),
            auditoria: Auditoria::nova(),
            flags: FeatureFlags::novo("armazem", 100),
            operacao: EstadoOperacao::novo(capacidade),
            caos: None,
            contador_trace: 0,
            contador_caos: 0,
            slo: Slo {
                nome: "disponibilidade",
                objetivo: 0.99,
            },
        }
    }

    fn proximo_trace_id(&mut self) -> TraceId {
        self.contador_trace = self.contador_trace.wrapping_add(1).max(1);
        let valor = self.contador_trace;
        let mut bytes = [0u8; 16];
        bytes[8..].copy_from_slice(&valor.to_be_bytes());
        if bytes.iter().all(|&b| b == 0) {
            bytes[15] = 1;
        }
        TraceId(bytes)
    }

    fn novo_span_id(&mut self) -> SpanId {
        self.contador_trace = self.contador_trace.wrapping_add(1).max(1);
        let valor = self.contador_trace;
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&valor.to_be_bytes());
        if bytes.iter().all(|&b| b == 0) {
            bytes[7] = 1;
        }
        SpanId(bytes)
    }

    fn novo_contexto(&mut self) -> TraceContext {
        let trace = self.proximo_trace_id();
        let span = self.novo_span_id();
        TraceContext::novo(trace, span, true)
    }
}

/// Decorator que aplica saúde, caos, métricas, tracing e logs em volta da
/// porta `Armazem`.
pub struct Nucleo {
    inner: Arc<dyn Armazem>,
    metricas: Metricas,
    obs: Arc<Mutex<EstadoObservabilidade>>,
    slo: Slo,
}

impl Nucleo {
    fn bloquear(&self) -> MutexGuard<'_, EstadoObservabilidade> {
        self.obs
            .lock()
            .expect("estado de observabilidade sem envenenamento")
    }

    /// Gera um contexto novo ou um filho do `traceparent` recebido.
    ///
    /// # Errors
    ///
    /// Devolve erro quando o `traceparent` não segue o formato W3C.
    pub fn contexto(&self, traceparent: Option<&str>) -> Result<TraceContext, ErroTraceContext> {
        let mut estado = self.bloquear();
        match traceparent {
            Some(valor) => {
                let pai = TraceContext::extrair(valor)?;
                Ok(pai.filho(estado.novo_span_id()))
            }
            None => Ok(estado.novo_contexto()),
        }
    }

    fn motivo_para_erro(motivo: Motivo) -> ErroArmazem {
        match motivo {
            Motivo::AindaNaoPronto => {
                ErroArmazem::Indisponivel("serviço ainda não está pronto".to_owned())
            }
            Motivo::Indisponivel => {
                ErroArmazem::Indisponivel("dependência obrigatória indisponível".to_owned())
            }
            Motivo::SomenteLeitura => ErroArmazem::SomenteLeitura,
            Motivo::Sobrecarga => ErroArmazem::Sobrecarga,
            Motivo::Drenando => ErroArmazem::Drenando,
            Motivo::Encerrado => ErroArmazem::Encerrado,
        }
    }

    fn aceitar(&self, operacao: Operacao) -> Resultado<()> {
        let mut estado = self.bloquear();
        estado
            .operacao
            .aceitar(operacao)
            .map_err(Self::motivo_para_erro)?;
        estado.operacao.em_voo += 1;
        let em_voo = estado.operacao.em_voo;
        estado.operacao.definir_carga(em_voo);
        Ok(())
    }

    fn concluir(&self) {
        let mut estado = self.bloquear();
        estado.operacao.em_voo = estado.operacao.em_voo.saturating_sub(1);
        let em_voo = estado.operacao.em_voo;
        estado.operacao.definir_carga(em_voo);
    }

    fn executar<T>(
        &self,
        contexto: &TraceContext,
        operacao: Operacao,
        nome: &str,
        campos: &[(&str, &str)],
        acao: impl FnOnce() -> Resultado<T>,
    ) -> Resultado<T> {
        self.aceitar(operacao)?;
        let inicio = Instant::now();
        let mut latencia_extra = 0u64;
        let mut erro_caos = false;
        {
            let mut estado = self.bloquear();
            estado.contador_caos = estado.contador_caos.wrapping_add(1);
            let contador = estado.contador_caos;
            let caos_habilitado = estado.flags.decisao("caos").0;
            if let Some(caos) = estado.caos.as_mut() {
                if !caos_habilitado {
                    let _ = caos;
                    // Kill switch desliga a injeção sem encerrar o experimento.
                } else {
                    let mut rng = caos.seed ^ contador.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let decidir = |x: &mut u64| {
                        *x ^= *x << 13;
                        *x ^= *x >> 7;
                        *x ^= *x << 17;
                        *x
                    };
                    let r_lat = decidir(&mut rng);
                    let r_erro = decidir(&mut rng);
                    let periodo_extra = 100u64
                        .checked_div(caos.cenario.percentual_extra)
                        .unwrap_or(u64::MAX);
                    if periodo_extra != u64::MAX && contador.is_multiple_of(periodo_extra) {
                        latencia_extra = caos.cenario.latencia_extra_ms;
                    }
                    let falha = (r_erro % 100) < caos.cenario.erro_percentual;
                    if falha {
                        if caos.cenario.fallback_leituras && operacao == Operacao::Leitura {
                            latencia_extra = 35 + (r_lat % 20);
                        } else {
                            erro_caos = true;
                        }
                    }
                }
            }
        }

        let resultado = if erro_caos {
            Err(ErroArmazem::FalhaInterna(
                "erro injetado pelo experimento de caos".to_owned(),
            ))
        } else {
            acao()
        };
        let duracao_ms = inicio.elapsed().as_millis() as u64 + latencia_extra;
        self.concluir();

        let erro = resultado.is_err();
        let mut estado = self.bloquear();
        estado.metricas_red.registrar(duracao_ms, erro);
        let status = if erro { Status::Erro } else { Status::Ok };
        estado
            .tracer
            .registrar(nome, *contexto, duracao_ms, status, campos);
        let trace_id = contexto.trace_id.hex();
        let span_id = contexto.span_id.hex();
        estado.logger.log(
            duracao_ms,
            if erro { Nivel::Warn } else { Nivel::Info },
            nome,
            Some(&trace_id),
            Some(&span_id),
            campos,
        );
        if let Some(caos) = estado.caos.as_mut() {
            caos.requisicoes += 1;
            caos.duracoes.push(duracao_ms);
            if erro {
                caos.erros += 1;
            }
        }
        resultado
    }

    /// Executa uma escrita com contexto explícito.
    ///
    /// # Errors
    ///
    /// Propaga erros de saúde, caos, validação e armazenamento.
    pub fn inserir_ctx(
        &self,
        contexto: &TraceContext,
        chave: Chave,
        valor: Valor,
    ) -> Resultado<()> {
        let nome = chave.as_str().to_owned();
        self.executar(
            contexto,
            Operacao::Escrita,
            "armazem.inserir",
            &[("chave", nome.as_str())],
            move || self.inner.inserir(chave, valor),
        )
    }

    /// Executa uma leitura com contexto explícito.
    ///
    /// # Errors
    ///
    /// Propaga erros de saúde, caos e armazenamento.
    pub fn obter_ctx(&self, contexto: &TraceContext, chave: &Chave) -> Resultado<Valor> {
        self.executar(
            contexto,
            Operacao::Leitura,
            "armazem.obter",
            &[("chave", chave.as_str())],
            || self.inner.obter(chave),
        )
    }

    /// Executa uma remoção com contexto explícito.
    ///
    /// # Errors
    ///
    /// Propaga erros de saúde, caos e armazenamento.
    pub fn remover_ctx(&self, contexto: &TraceContext, chave: &Chave) -> Resultado<Valor> {
        self.executar(
            contexto,
            Operacao::Escrita,
            "armazem.remover",
            &[("chave", chave.as_str())],
            || self.inner.remover(chave),
        )
    }

    /// Executa uma listagem com contexto explícito.
    ///
    /// # Errors
    ///
    /// Propaga erros de saúde, caos e armazenamento.
    pub fn listar_ctx(&self, contexto: &TraceContext, prefixo: &str) -> Resultado<Vec<Chave>> {
        self.executar(
            contexto,
            Operacao::Leitura,
            "armazem.listar",
            &[("prefixo", prefixo)],
            || self.inner.listar(prefixo),
        )
    }
}

impl Armazem for Nucleo {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        let contexto = self.contexto(None).map_err(|erro| {
            ErroArmazem::FalhaInterna(format!("falha ao criar contexto de trace: {erro:?}"))
        })?;
        self.inserir_ctx(&contexto, chave, valor)
    }

    fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        let contexto = self.contexto(None).map_err(|erro| {
            ErroArmazem::FalhaInterna(format!("falha ao criar contexto de trace: {erro:?}"))
        })?;
        self.obter_ctx(&contexto, chave)
    }

    fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        let contexto = self.contexto(None).map_err(|erro| {
            ErroArmazem::FalhaInterna(format!("falha ao criar contexto de trace: {erro:?}"))
        })?;
        self.remover_ctx(&contexto, chave)
    }

    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        let contexto = self.contexto(None).map_err(|erro| {
            ErroArmazem::FalhaInterna(format!("falha ao criar contexto de trace: {erro:?}"))
        })?;
        self.listar_ctx(&contexto, prefixo)
    }
}

/// Serviço de aplicação usado pela CLI e pelo servidor.
pub struct Servico {
    nucleo: Arc<Nucleo>,
    importador: Mutex<Option<Importador>>,
    metricas: Metricas,
    config: ConfigServico,
    obs: Arc<Mutex<EstadoObservabilidade>>,
    cluster: Option<Arc<ClusterRuntime>>,
}

impl Servico {
    /// Monta o serviço local a partir da configuração.
    ///
    /// # Errors
    ///
    /// Retorna erro de configuração, persistência ou do armazenamento.
    pub fn abrir(config: ConfigServico) -> Result<Self, ErroServico> {
        let (armazem, metricas, cluster): (
            Arc<dyn Armazem>,
            Metricas,
            Option<Arc<ClusterRuntime>>,
        ) = match &config.modo {
            ModoArmazenamento::Memoria => {
                let store = ArmazemSharded::novo(config.shards)
                    .map_err(|erro| ErroServico::Configuracao(erro.to_string()))?;
                let metricas = store.metricas();
                (Arc::new(store), metricas, None)
            }
            ModoArmazenamento::Arquivo(caminho) => {
                if config.usar_mmap && std::path::Path::new(caminho).exists() {
                    Persistente::verificar_com_mmap_com_perfil(caminho, config.perfil_wal)
                        .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                }
                let persistente = Persistente::abrir_com_perfil(
                    caminho,
                    config.shards,
                    config.fsync,
                    config.perfil_wal,
                )
                .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                let metricas = persistente.metricas();
                (Arc::new(persistente), metricas, None)
            }
            ModoArmazenamento::Cluster(cluster_config) => {
                let persistente = Persistente::abrir_com_perfil(
                    &cluster_config.data_dir,
                    config.shards,
                    config.fsync,
                    config.perfil_wal,
                )
                .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                let metricas = persistente.metricas();
                let local: Arc<dyn Armazem> = Arc::new(persistente);
                let runtime = ClusterRuntime::abrir(cluster_config.clone(), local)
                    .map_err(ErroServico::Configuracao)?;
                let replicado: Arc<dyn Armazem> =
                    Arc::new(ArmazemReplicado::novo(Arc::clone(&runtime)));
                (replicado, metricas, Some(runtime))
            }
        };
        let mut estado = EstadoObservabilidade::novo(config.capacidade_requisicoes);
        estado.operacao.iniciar();
        let obs = Arc::new(Mutex::new(estado));
        let slo = Slo {
            nome: "disponibilidade",
            objetivo: 0.99,
        };
        let nucleo = Arc::new(Nucleo {
            inner: armazem,
            metricas: metricas.clone(),
            obs: Arc::clone(&obs),
            slo,
        });
        let importador = Importador::novo(
            Arc::clone(&nucleo) as Arc<dyn Armazem>,
            config.capacidade_importacao,
            metricas.clone(),
        )
        .map_err(ErroServico::Armazem)?;
        Ok(Self {
            nucleo,
            importador: Mutex::new(Some(importador)),
            metricas,
            config,
            obs,
            cluster,
        })
    }

    #[must_use]
    pub fn config(&self) -> &ConfigServico {
        &self.config
    }

    #[must_use]
    pub fn nucleo(&self) -> Arc<Nucleo> {
        Arc::clone(&self.nucleo)
    }

    #[must_use]
    pub fn metricas(&self) -> Metricas {
        self.metricas.clone()
    }

    #[must_use]
    pub fn metricas_snapshot(&self) -> MetricasSnapshot {
        self.metricas.snapshot()
    }

    /// Gera contexto novo ou filho do `traceparent` informado.
    ///
    /// # Errors
    ///
    /// Devolve erro para `traceparent` inválido.
    pub fn contexto(&self, traceparent: Option<&str>) -> Result<TraceContext, ErroTraceContext> {
        self.nucleo.contexto(traceparent)
    }

    pub fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.nucleo.inserir(chave, valor)
    }

    pub fn inserir_ctx(
        &self,
        contexto: &TraceContext,
        chave: Chave,
        valor: Valor,
    ) -> Resultado<()> {
        self.nucleo.inserir_ctx(contexto, chave, valor)
    }

    pub fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        self.nucleo.obter(chave)
    }

    pub fn obter_ctx(&self, contexto: &TraceContext, chave: &Chave) -> Resultado<Valor> {
        self.nucleo.obter_ctx(contexto, chave)
    }

    pub fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        self.nucleo.remover(chave)
    }

    pub fn remover_ctx(&self, contexto: &TraceContext, chave: &Chave) -> Resultado<Valor> {
        self.nucleo.remover_ctx(contexto, chave)
    }

    pub fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        self.nucleo.listar(prefixo)
    }

    pub fn listar_ctx(&self, contexto: &TraceContext, prefixo: &str) -> Resultado<Vec<Chave>> {
        self.nucleo.listar_ctx(contexto, prefixo)
    }

    /// Enfileira uma importação no ator de importação.
    ///
    /// # Errors
    ///
    /// Propaga erro de saúde, sobrecarga ou armazenamento.
    pub fn importar(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.nucleo.aceitar(Operacao::Escrita)?;
        self.nucleo.concluir();
        let guarda = self
            .importador
            .lock()
            .expect("importador sem envenenamento");
        let importador = guarda
            .as_ref()
            .ok_or_else(|| ErroArmazem::FalhaInterna("importador encerrado".to_owned()))?;
        importador.importar(chave, valor)
    }

    /// Fecha a fila de importação e drena o que foi enfileirado.
    ///
    /// # Errors
    ///
    /// Propaga erro do worker de importação.
    pub fn encerrar(&self) -> Resultado<()> {
        let mut guarda = self
            .importador
            .lock()
            .expect("importador sem envenenamento");
        let resultado = match guarda.take() {
            Some(mut importador) => importador.encerrar(),
            None => Ok(()),
        };
        let mut estado = self.bloquear();
        estado.operacao.iniciar_drenagem();
        estado.operacao.definir_carga(0);
        estado.operacao.finalizar();
        if let Some(runtime) = &self.cluster {
            runtime.parar();
        }
        resultado
    }

    fn bloquear(&self) -> MutexGuard<'_, EstadoObservabilidade> {
        self.obs
            .lock()
            .expect("estado de observabilidade sem envenenamento")
    }

    #[must_use]
    pub fn saude(&self) -> Saude {
        let estado = self.bloquear();
        Saude {
            estado: estado.operacao.estado,
            modo: estado.operacao.modo,
            liveness: estado.operacao.liveness(),
            readiness: estado.operacao.readiness(),
            em_voo: estado.operacao.em_voo,
            capacidade: estado.operacao.capacidade,
        }
    }

    #[must_use]
    pub fn liveness(&self) -> bool {
        self.bloquear().operacao.liveness()
    }

    #[must_use]
    pub fn readiness(&self) -> bool {
        self.bloquear().operacao.readiness()
    }

    #[must_use]
    pub fn metricas_prometheus(&self) -> String {
        expor_prometheus(&self.bloquear().metricas_red)
    }

    #[must_use]
    pub fn metricas_red(&self) -> MetricasRed {
        self.bloquear().metricas_red.clone()
    }

    #[must_use]
    pub fn slo(&self) -> ResultadoSlo {
        let estado = self.bloquear();
        estado
            .slo
            .avaliar(estado.metricas_red.erros, estado.metricas_red.requisicoes)
    }

    #[must_use]
    pub fn logs(&self) -> Vec<String> {
        self.bloquear().logger.linhas.clone()
    }

    #[must_use]
    pub fn spans(&self) -> Vec<Span> {
        self.bloquear().tracer.spans.clone()
    }

    #[must_use]
    pub fn auditoria(&self) -> Vec<String> {
        self.bloquear().auditoria.linhas.clone()
    }

    pub fn registrar_auditoria(&self, ator: &str, acao: &str, recurso: &str, resultado: &str) {
        let mut estado = self.bloquear();
        estado
            .auditoria
            .registrar(0, ator, acao, recurso, resultado);
    }

    pub fn degradar_somente_leitura(&self) {
        self.bloquear().operacao.degradar_para_somente_leitura();
    }

    pub fn normalizar(&self) {
        self.bloquear().operacao.normalizar();
    }

    pub fn definir_dependencia(&self, nome: &str, saudavel: bool) {
        self.bloquear().operacao.dependencia(nome, saudavel);
    }

    pub fn drenar(&self) {
        self.bloquear().operacao.iniciar_drenagem();
    }

    pub fn kill_switch(&self) {
        self.bloquear().flags.kill_switch();
    }

    #[must_use]
    pub fn flag_decisao(&self, usuario: &str) -> (bool, &'static str) {
        let (ativa, origem) = self.bloquear().flags.decisao(usuario);
        let nome = match origem {
            armazem_obs::logs::OrigemFlag::KillSwitch => "kill_switch",
            armazem_obs::logs::OrigemFlag::Override => "override",
            armazem_obs::logs::OrigemFlag::Rollout => "rollout",
            armazem_obs::logs::OrigemFlag::ForaDoRollout => "fora_do_rollout",
        };
        (ativa, nome)
    }

    /// Ativa a injeção determinística de caos no caminho das operações.
    pub fn iniciar_caos(&self, cenario: CenarioCaos, seed: u64) {
        let mut estado = self.bloquear();
        estado.caos = Some(CaosAtivo {
            cenario,
            seed,
            duracoes: Vec::new(),
            erros: 0,
            requisicoes: 0,
        });
        estado.contador_caos = 0;
    }

    /// Encerra o experimento e calcula o resultado com as operações reais.
    ///
    /// # Errors
    ///
    /// Devolve erro quando não existe experimento ativo.
    pub fn finalizar_caos(&self) -> Result<ResultadoCaos, ErroServico> {
        let mut estado = self.bloquear();
        let Some(caos) = estado.caos.take() else {
            return Err(ErroServico::Configuracao(
                "nenhum experimento de caos ativo".to_owned(),
            ));
        };
        let mut duracoes = caos.duracoes;
        duracoes.sort_unstable();
        let p95 = if duracoes.is_empty() {
            0
        } else {
            let indice = ((duracoes.len() as f64 * 0.95).ceil() as usize)
                .saturating_sub(1)
                .min(duracoes.len() - 1);
            duracoes[indice]
        };
        let total = caos.requisicoes.max(1);
        let disponibilidade = (total - caos.erros) as f64 / total as f64;
        let erro_permitido = (1.0 - estado.slo.objetivo) * total as f64;
        let burn_rate = if erro_permitido == 0.0 {
            0.0
        } else {
            caos.erros as f64 / erro_permitido
        };
        let latencia_ok = p95 <= 200;
        let disponibilidade_ok = caos.erros as f64 <= erro_permitido;
        Ok(ResultadoCaos {
            nome: caos.cenario.nome,
            requisicoes: caos.requisicoes,
            erros: caos.erros,
            p95_ms: p95,
            disponibilidade,
            latencia_ok,
            disponibilidade_ok,
            burn_rate,
            acao: acao_por_burn_rate(burn_rate),
        })
    }

    /// Escreve o estado de saúde em texto curto para a CLI e o protocolo.
    #[must_use]
    pub fn formatar_saude(&self) -> String {
        let saude = self.saude();
        let cluster = match &self.cluster {
            Some(runtime) => format!(
                " cluster_id={} lider={:?} termo={}",
                runtime.id(),
                runtime.lider(),
                runtime.termo()
            ),
            None => String::new(),
        };
        format!(
            "ok: pronto={} liveness={} readiness={} modo={:?} em_voo={}/{}{}",
            saude.readiness,
            saude.liveness,
            saude.readiness,
            saude.modo,
            saude.em_voo,
            saude.capacidade,
            cluster
        )
    }

    #[must_use]
    pub fn cluster(&self) -> Option<Arc<ClusterRuntime>> {
        self.cluster.clone()
    }

    /// Escreve linhas de log em um destino, útil para depuração e testes.
    pub fn escrever_logs(&self, destino: &mut impl Write) -> std::io::Result<()> {
        for linha in self.logs() {
            writeln!(destino, "{linha}")?;
        }
        Ok(())
    }
}

/// Resultado da avaliação de SLO no momento da consulta.
pub type ResultadoSlo = armazem_obs::metrics::ResultadoSlo;

/// Cenário de caos usado pela CLI e pelo comando administrativo do protocolo.
#[must_use]
pub fn cenario_caos_padrao() -> CenarioCaos {
    CenarioCaos {
        nome: "caos_protocolo",
        latencia_base_ms: 30,
        jitter_ms: 30,
        latencia_extra_ms: 180,
        percentual_extra: 20,
        erro_percentual: 5,
        fallback_leituras: true,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use armazem_obs::trace::TraceContext;

    fn servico() -> Servico {
        Servico::abrir(ConfigServico::default()).expect("serviço")
    }

    #[test]
    fn servico_mede_red_trace_log_e_saude() {
        let servico = servico();
        assert!(servico.readiness());
        let chave = Chave::nova("sku-1").unwrap();
        let valor = Valor::novo(b"abc".to_vec()).unwrap();
        let ctx = servico
            .contexto(Some(
                "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
            ))
            .expect("traceparent");
        servico
            .inserir_ctx(&ctx, chave.clone(), valor)
            .expect("inserir");
        assert_eq!(servico.obter(&chave).expect("obter").as_slice(), b"abc");
        let red = servico.metricas_red();
        assert_eq!(red.requisicoes, 2);
        assert_eq!(red.erros, 0);
        assert!(
            servico
                .metricas_prometheus()
                .contains("http_requisicoes_total 2")
        );
        let spans = servico.spans();
        assert!(spans.iter().any(|span| span.contexto == ctx));
        assert_eq!(spans[0].contexto.trace_id, ctx.trace_id);
        let logs = servico.logs();
        assert!(logs.iter().any(|linha| linha.contains(&ctx.trace_id.hex())));
        let saude = servico.saude();
        assert_eq!(saude.estado, Estado::Pronto);
        assert_eq!(saude.modo, Modo::Normal);
        servico.encerrar().expect("encerrar");
        assert!(!servico.liveness());
    }

    #[test]
    fn servico_respeita_somente_leitura_e_sobrecarga() {
        let config = ConfigServico {
            capacidade_requisicoes: 1,
            ..ConfigServico::default()
        };
        let servico = Servico::abrir(config).expect("serviço");
        servico.degradar_somente_leitura();
        let chave = Chave::nova("sku-1").unwrap();
        let valor = Valor::novo(b"v".to_vec()).unwrap();
        assert_eq!(
            servico.inserir(chave.clone(), valor),
            Err(ErroArmazem::SomenteLeitura)
        );
        servico.normalizar();
        let _ = servico.inserir(chave.clone(), Valor::novo(b"v".to_vec()).unwrap());
        let saude = servico.saude();
        assert_eq!(saude.estado, Estado::Pronto);
        servico.drenar();
        assert!(!servico.readiness());
        assert_eq!(servico.obter(&chave), Err(ErroArmazem::Drenando));
        servico.encerrar().expect("encerrar");
    }

    #[test]
    fn perfil_rapido_e_baseline_reproduzem_o_mesmo_estado() {
        let dir = std::env::temp_dir().join(format!("armazem-service-fast-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let caminho = dir.to_string_lossy().to_string();
        {
            let config = ConfigServico {
                modo: ModoArmazenamento::Arquivo(caminho.clone()),
                perfil_wal: PerfilWal::Baseline,
                ..ConfigServico::default()
            };
            let servico = Servico::abrir(config).expect("baseline");
            servico
                .inserir(
                    Chave::nova("sku-1").unwrap(),
                    Valor::novo(b"abc".to_vec()).unwrap(),
                )
                .expect("inserir");
            servico.encerrar().expect("encerrar");
        }
        let relatorio_base = Persistente::verificar_com_perfil(&caminho, PerfilWal::Baseline)
            .expect("verificar baseline");
        let relatorio_rapido = Persistente::verificar_com_perfil(&caminho, PerfilWal::Rapido)
            .expect("verificar rapido");
        assert_eq!(relatorio_base, relatorio_rapido);
        {
            let config = ConfigServico {
                modo: ModoArmazenamento::Arquivo(caminho.clone()),
                perfil_wal: PerfilWal::Rapido,
                ..ConfigServico::default()
            };
            let servico = Servico::abrir(config).expect("rapido");
            assert_eq!(
                servico
                    .obter(&Chave::nova("sku-1").unwrap())
                    .expect("ler")
                    .as_slice(),
                b"abc"
            );
            servico.encerrar().expect("encerrar");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn caos_injeta_erro_e_calcula_resultado() {
        let servico = servico();
        let cenario = CenarioCaos {
            nome: "teste",
            latencia_base_ms: 10,
            jitter_ms: 0,
            latencia_extra_ms: 0,
            percentual_extra: 0,
            erro_percentual: 100,
            fallback_leituras: false,
        };
        servico.iniciar_caos(cenario, 42);
        let chave = Chave::nova("sku-1").unwrap();
        let _ = servico.inserir(chave.clone(), Valor::novo(b"v".to_vec()).unwrap());
        let resultado = servico.finalizar_caos().expect("resultado");
        assert_eq!(resultado.requisicoes, 1);
        assert_eq!(resultado.erros, 1);
        assert!(!resultado.disponibilidade_ok);
        servico.encerrar().expect("encerrar");
    }
}
