use axum::{
    Json, Router,
    extract::rejection::JsonRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NovoItem {
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug, Error)]
enum ErroValidacao {
    #[error("nome não pode ser vazio")]
    NomeVazio,
    #[error("preço deve ser maior que zero")]
    PrecoInvalido,
}

impl NovoItem {
    fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        let mut erros = Vec::new();
        if self.nome.trim().is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }
        if erros.is_empty() {
            Ok(())
        } else {
            Err(erros)
        }
    }
}

#[derive(Debug, Serialize)]
struct ProblemDetails {
    #[serde(rename = "type")]
    tipo: String,
    title: String,
    status: u16,
    detail: String,
}

#[derive(Debug, Error)]
enum ApiError {
    #[error("dados inválidos")]
    Validation(Vec<ErroValidacao>),
    #[error(transparent)]
    Json(#[from] JsonRejection),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, detail) = match self {
            Self::Validation(erros) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Validação falhou",
                erros
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; "),
            ),
            Self::Json(rejeicao) => (
                rejeicao.status(),
                "JSON inválido",
                rejeicao.body_text(),
            ),
        };

        let problema = ProblemDetails {
            tipo: format!("https://lets-rust.dev/problems/{}", status.as_u16()),
            title: title.to_owned(),
            status: status.as_u16(),
            detail,
        };

        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problema),
        )
            .into_response()
    }
}

async fn criar(
    payload: Result<Json<NovoItem>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(novo) = payload?;
    novo.validar().map_err(ApiError::Validation)?;

    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, "/itens/1".to_owned())],
        Json(novo),
    ))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new().route("/itens", post(criar));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
