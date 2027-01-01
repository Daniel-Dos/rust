//! Observabilidade e operação didáticas para o `armazem`: tracing com
//! contexto W3C, métricas e SLO, logs correlacionados, feature flags,
//! máquina de estados de saúde e experimento de caos determinístico.
//!
//! O crate não depende de crates externas; o objetivo é mostrar os contratos
//! e formatos de dados que bibliotecas como `tracing`, `opentelemetry` e
//! `prometheus` usam na prática.

pub mod caos;
pub mod logs;
pub mod metrics;
pub mod operacao;
pub mod trace;

pub use caos::{CenarioCaos, ResultadoCaos, acao_por_burn_rate, simular_caos};
pub use logs::{Auditoria, FeatureFlags, Logger, Nivel, OrigemFlag, sanitizar_campo};
pub use metrics::{Histograma, MetricasRed, ResultadoSlo, Slo, expor_prometheus, rotulo_seguro};
pub use operacao::{Dependencia, Estado, Modo, Motivo, Operacao, Servico};
pub use trace::{
    Amostrador, ErroTraceContext, Span, SpanId, Status, TraceContext, TraceId, Tracer,
    bytes_para_hex,
};
