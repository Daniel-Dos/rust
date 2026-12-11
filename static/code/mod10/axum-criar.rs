use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
};

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

// O corpo do POST: só o que o cliente manda. O `id` é gerado pelo servidor.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NovoItem {
    nome: String,
    preco_centavos: i64,
}

#[derive(Clone)]
struct AppState {
    itens: Arc<RwLock<HashMap<i64, Item>>>,
    // Contador sem lock: `fetch_add` é atômico. O `Arc` existe porque o estado é clonado.
    proximo_id: Arc<AtomicI64>,
}

async fn listar(State(state): State<AppState>) -> Json<Vec<Item>> {
    let itens = state.itens.read().await;
    let mut lista: Vec<Item> = itens.values().cloned().collect();
    lista.sort_by_key(|item| item.id);
    Json(lista)
}

async fn criar(
    // `State` vem antes: o `Json` consome o corpo, então precisa ser o último.
    State(state): State<AppState>,
    Json(novo): Json<NovoItem>,
) -> (StatusCode, Json<Item>) {
    let id = state.proximo_id.fetch_add(1, Ordering::Relaxed);
    let item = Item {
        id,
        nome: novo.nome,
        preco_centavos: novo.preco_centavos,
    };

    state.itens.write().await.insert(id, item.clone());
    (StatusCode::CREATED, Json(item))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let state = AppState {
        itens: Arc::new(RwLock::new(HashMap::new())),
        proximo_id: Arc::new(AtomicI64::new(1)),
    };

    let app = Router::new()
        .route("/itens", get(listar).post(criar))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000/itens");
    axum::serve(listener, app).await?;
    Ok(())
}
