mod db;
mod error;
mod repo;
mod routes;
mod state;
mod telemetry;

use std::env;

use axum::{
    body::Body,
    http::{HeaderName, Request},
};
use state::AppState;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    telemetry::init_tracing()?;

    let database_url =
        env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://catalogo.db".to_owned());
    let pool = db::conectar(&database_url).await?;
    // O schema já foi aplicado por `sqlx migrate run` antes de subir a API.

    let metrics = telemetry::init_metrics()?;
    let state = AppState {
        repo: repo::Repo::new(pool.clone()),
        pool: pool.clone(),
        metrics,
    };

    let app = routes::router(state)
        .layer(axum::middleware::from_fn(telemetry::metricas))
        .layer(TraceLayer::new_for_http().make_span_with(span_http))
        .layer(SetRequestIdLayer::new(
            HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::x_request_id());

    let addr = env::var("APP_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_owned());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!(%addr, "catalogo-api iniciada");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    pool.close().await;
    info!("servidor encerrado");
    Ok(())
}

fn span_http(req: &Request<Body>) -> tracing::Span {
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or("-");

    tracing::info_span!(
        "http",
        method = %req.method(),
        path = %req.uri().path(),
        request_id = %request_id
    )
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("falha ao escutar Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("falha ao escutar SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("sinal de encerramento recebido");
}
