use axum::{Router, http::StatusCode, routing::get};
use tokio::net::TcpListener;

async fn raiz() -> &'static str {
    "Let's Rust"
}

async fn nao_encontrada() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "rota não encontrada")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new().route("/", get(raiz)).fallback(nao_encontrada);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
