//! Composition root do `catalogo-api`: o único lugar que conhece todas as
//! implementações concretas. O restante do serviço fica em `lib.rs`.

use std::sync::Arc;

use axum::{Router, routing::get};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

use catalogo_api::{
    api::{AppState, listar_produtos},
    config::AppConfig,
    repo::PostgresProdutoRepository,
    servico::ServicoProdutos,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::carregar()?;

    let pool = PgPoolOptions::new()
        .max_connections(config.pool_max)
        .acquire_timeout(config.pool_timeout())
        .connect(config.database_url.revelar())
        .await?;

    // Injeção de dependência explícita: infraestrutura entra no serviço,
    // serviço entra no estado, estado entra no router.
    let repo = Arc::new(PostgresProdutoRepository::new(pool));
    let servico = Arc::new(ServicoProdutos::new(repo));

    let app = Router::new()
        .route("/produtos", get(listar_produtos))
        .with_state(AppState { servico });

    let listener = TcpListener::bind(("0.0.0.0", config.porta)).await?;
    tracing::info!("catalogo-api ouvindo em {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
