use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use catalogo_core::ErroValidacao;
use serde::Serialize;
use thiserror::Error;

/// Corpo de erro no formato Problem Details (RFC 9457).
#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub tipo: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
}

/// Erros que a API sabe traduzir para respostas HTTP.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("item não encontrado")]
    NotFound,
    #[error("conflito: {0}")]
    Conflict(String),
    #[error("dados inválidos")]
    Validation(Vec<ErroValidacao>),
    #[error(transparent)]
    Json(#[from] JsonRejection),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Json(rejeicao) => rejeicao.status(),
            Self::Database(erro) => match erro {
                sqlx::Error::RowNotFound => StatusCode::NOT_FOUND,
                sqlx::Error::PoolTimedOut => StatusCode::SERVICE_UNAVAILABLE,
                sqlx::Error::Database(db) if db.is_unique_violation() => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
        }
    }

    fn title(&self) -> &'static str {
        match self.status() {
            StatusCode::NOT_FOUND => "Não encontrado",
            StatusCode::CONFLICT => "Conflito",
            StatusCode::BAD_REQUEST => "Requisição inválida",
            StatusCode::UNSUPPORTED_MEDIA_TYPE => "Mídia não suportada",
            StatusCode::UNPROCESSABLE_ENTITY => "Validação falhou",
            StatusCode::SERVICE_UNAVAILABLE => "Serviço indisponível",
            _ => "Erro interno",
        }
    }

    fn detail(&self) -> String {
        match self {
            Self::Validation(erros) => erros
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
            Self::Json(rejeicao) => rejeicao.body_text(),
            Self::Conflict(mensagem) => mensagem.clone(),
            Self::Database(erro) => match self.status() {
                StatusCode::CONFLICT => "já existe um item com esse nome".to_owned(),
                StatusCode::SERVICE_UNAVAILABLE => {
                    "tempo esgotado ao obter conexão do pool".to_owned()
                }
                StatusCode::NOT_FOUND => "item não encontrado".to_owned(),
                _ => {
                    tracing::error!(error = %erro, "falha interna no banco");
                    "erro interno; consulte os logs do servidor".to_owned()
                }
            },
            outro => outro.to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        let problema = ProblemDetails {
            tipo: format!("https://lets-rust.dev/problems/{}", status.as_u16()),
            title: self.title().to_owned(),
            status: status.as_u16(),
            detail: self.detail(),
        };

        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problema),
        )
            .into_response()
    }
}
