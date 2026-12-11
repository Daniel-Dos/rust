use std::time::Instant;

use axum::{
    Router,
    extract::Request,
    http::StatusCode,
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use tower_http::trace::TraceLayer;

async fn raiz() -> &'static str {
    "Let's Rust"
}

async fn nao_encontrada() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "rota não encontrada")
}

// Middleware próprio: recebe a requisição, chama a pilha interna e devolve a resposta.
async fn medir(req: Request, next: Next) -> Response {
    let inicio = Instant::now();
    let resposta = next.run(req).await;
    println!("{} levou {:?}", resposta.status(), inicio.elapsed());
    resposta
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new()
        .route("/", get(raiz))
        .fallback(nao_encontrada)
        // `layer` vale para as rotas já adicionadas; adicione rotas antes dele.
        .layer(TraceLayer::new_for_http())
        // Camada mais externa: vê a requisição antes e a resposta depois do trace.
        .layer(middleware::from_fn(medir));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
