use tracing::{info, instrument, warn};

#[instrument(fields(pedido = id))]
async fn processar(id: u64) {
    info!(itens = 3, "iniciando processamento");
    warn!("estoque baixo");
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    processar(42).await;
}
