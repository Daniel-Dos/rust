use axum::Router;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filtro = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));

    fmt().json().with_env_filter(filtro).init();

    let app: Router = Router::new().layer(TraceLayer::new_for_http());
    let _ = app;
    Ok(())
}
