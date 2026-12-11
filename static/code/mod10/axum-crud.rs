use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NovoItem {
    nome: String,
    preco_centavos: i64,
}

// Só `limite` aqui; `offset` fica no desafio do laboratório.
// `Option<usize>` já aceita o campo ausente na query string.
#[derive(Deserialize)]
struct Limite {
    limite: Option<usize>,
}

#[derive(Clone)]
struct AppState {
    itens: Arc<RwLock<HashMap<i64, Item>>>,
    proximo_id: Arc<AtomicI64>,
}

async fn listar(
    State(state): State<AppState>,
    Query(filtro): Query<Limite>,
) -> Json<Vec<Item>> {
    let itens = state.itens.read().await;
    let mut lista: Vec<Item> = itens.values().cloned().collect();
    lista.sort_by_key(|item| item.id);
    if let Some(limite) = filtro.limite {
        lista.truncate(limite);
    }
    Json(lista)
}

// `Result<A, B>` vira resposta quando os dois lados implementam `IntoResponse`.
async fn buscar(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Item>, StatusCode> {
    let itens = state.itens.read().await;
    itens
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn criar(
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

async fn atualizar(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(novo): Json<NovoItem>,
) -> Result<Json<Item>, StatusCode> {
    let mut itens = state.itens.write().await;
    let item = itens.get_mut(&id).ok_or(StatusCode::NOT_FOUND)?;
    item.nome = novo.nome;
    item.preco_centavos = novo.preco_centavos;
    Ok(Json(item.clone()))
}

async fn remover(State(state): State<AppState>, Path(id): Path<i64>) -> StatusCode {
    match state.itens.write().await.remove(&id) {
        Some(_) => StatusCode::NO_CONTENT,
        None => StatusCode::NOT_FOUND,
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let state = AppState {
        itens: Arc::new(RwLock::new(HashMap::new())),
        proximo_id: Arc::new(AtomicI64::new(1)),
    };

    let app = Router::new()
        .route("/itens", get(listar).post(criar))
        .route("/itens/{id}", get(buscar).put(atualizar).delete(remover))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000/itens");
    axum::serve(listener, app).await?;
    Ok(())
}
