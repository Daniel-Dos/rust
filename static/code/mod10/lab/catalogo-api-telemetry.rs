use std::{env, time::Instant};

use anyhow::Context;
use axum::{
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use tracing_subscriber::{EnvFilter, fmt};

/// Configura logs em texto no desenvolvimento e JSON em produção.
pub fn init_tracing() -> anyhow::Result<()> {
    let filtro = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));

    if env::var("APP_ENV").as_deref() == Ok("production") {
        fmt().json().with_env_filter(filtro).init();
    } else {
        fmt().with_env_filter(filtro).init();
    }

    Ok(())
}

/// Instala o recorder Prometheus e devolve o handle usado em `/metrics`.
pub fn init_metrics() -> anyhow::Result<PrometheusHandle> {
    PrometheusBuilder::new()
        .install_recorder()
        .context("falha ao instalar o recorder Prometheus")
}

/// Conta requisições e mede a duração por rota e status.
pub async fn metricas(req: Request, next: Next) -> Response {
    let inicio = Instant::now();
    let metodo = req.method().as_str().to_owned();
    let rota = req
        .extensions()
        .get::<MatchedPath>()
        .map(|caminho| caminho.as_str().to_owned())
        .unwrap_or_else(|| "sem-rota".to_owned());

    let resposta = next.run(req).await;
    let status = resposta.status().as_u16().to_string();

    metrics::counter!(
        "http_requests_total",
        "method" => metodo,
        "route" => rota.clone(),
        "status" => status
    )
    .increment(1);
    metrics::histogram!("http_request_duration_seconds", "route" => rota)
        .record(inicio.elapsed().as_secs_f64());

    resposta
}
