use std::time::Duration;

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use catalogo_core::{Item, NovoItem};

use crate::{error::ApiError, state::AppState};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route("/metrics", get(metrics))
        .route("/itens", get(listar).post(criar))
        .route("/itens/{id}", get(buscar).put(atualizar).delete(remover))
        .fallback(nao_encontrado)
        .with_state(state)
}

async fn live() -> StatusCode {
    StatusCode::OK
}

async fn ready(State(state): State<AppState>) -> StatusCode {
    let consulta = tokio::time::timeout(
        Duration::from_secs(2),
        sqlx::query("SELECT 1").execute(&state.pool),
    )
    .await;

    match consulta {
        Ok(Ok(_)) => StatusCode::OK,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        state.metrics.render(),
    )
}

async fn listar(State(state): State<AppState>) -> Result<Json<Vec<Item>>, ApiError> {
    Ok(Json(state.repo.listar().await?))
}

async fn buscar(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Item>, ApiError> {
    state
        .repo
        .buscar(id)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

async fn criar(
    State(state): State<AppState>,
    payload: Result<Json<NovoItem>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(novo) = payload?;
    novo.validar().map_err(ApiError::Validation)?;

    let item = match state.repo.criar(&novo).await {
        Ok(item) => item,
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => {
            return Err(ApiError::Conflict("nome já cadastrado".to_owned()));
        }
        Err(erro) => return Err(erro.into()),
    };
    let local = format!("/itens/{}", item.id);

    Ok((StatusCode::CREATED, [(header::LOCATION, local)], Json(item)))
}

async fn atualizar(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    payload: Result<Json<NovoItem>, JsonRejection>,
) -> Result<Json<Item>, ApiError> {
    let Json(novo) = payload?;
    novo.validar().map_err(ApiError::Validation)?;

    state
        .repo
        .atualizar(id, &novo)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

async fn remover(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if state.repo.remover(id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

async fn nao_encontrado() -> ApiError {
    ApiError::NotFound
}
