use std::{collections::HashMap, sync::Arc};

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use tokio::sync::RwLock;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

// Tudo dentro do estado é barato de clonar: `Arc` compartilha, não copia.
#[derive(Clone)]
struct AppState {
    itens: Arc<RwLock<HashMap<i64, Item>>>,
}

// `State<AppState>` chega por parâmetro; o handler não cria nem busca o estado.
async fn listar(State(state): State<AppState>) -> Json<Vec<Item>> {
    let itens = state.itens.read().await;
    let mut lista: Vec<Item> = itens.values().cloned().collect();
    lista.sort_by_key(|item| item.id);
    Json(lista)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut itens = HashMap::new();
    itens.insert(
        1,
        Item {
            id: 1,
            nome: "Caneta".to_owned(),
            preco_centavos: 250,
        },
    );

    let state = AppState {
        itens: Arc::new(RwLock::new(itens)),
    };

    let app = Router::new()
        .route("/itens", get(listar))
        // O estado entra depois de todas as rotas: um `Router<AppState>` vira `Router<()>`.
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000/itens");
    axum::serve(listener, app).await?;
    Ok(())
}
