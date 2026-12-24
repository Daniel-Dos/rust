use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErroValidacao {
    #[error("sku não pode ser vazio")]
    SkuVazio,
    #[error("nome não pode ser vazio")]
    NomeVazio,
    #[error("preço deve ser maior que zero")]
    PrecoInvalido,
}

impl ErroValidacao {
    fn campo(&self) -> &'static str {
        match self {
            Self::SkuVazio => "sku",
            Self::NomeVazio => "nome",
            Self::PrecoInvalido => "precoCentavos",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CampoInvalido {
    pub campo: &'static str,
    pub mensagem: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub tipo: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub erros: Vec<CampoInvalido>,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("dados inválidos")]
    Validacao(Vec<ErroValidacao>),
    #[error("produto não encontrado")]
    NaoEncontrado,
    #[error("conflito: {0}")]
    Conflito(String),
    #[error("erro interno")]
    Interno(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, tipo, title, detail, erros) = match self {
            Self::Validacao(lista) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "https://lets-rust.dev/problems/validacao",
                "Dados inválidos",
                "um ou mais campos são inválidos".to_owned(),
                lista
                    .iter()
                    .map(|erro| CampoInvalido {
                        campo: erro.campo(),
                        mensagem: erro.to_string(),
                    })
                    .collect(),
            ),
            Self::NaoEncontrado => (
                StatusCode::NOT_FOUND,
                "https://lets-rust.dev/problems/nao-encontrado",
                "Não encontrado",
                "produto não existe".to_owned(),
                Vec::new(),
            ),
            Self::Conflito(motivo) => (
                StatusCode::CONFLICT,
                "https://lets-rust.dev/problems/conflito",
                "Conflito",
                motivo,
                Vec::new(),
            ),
            Self::Interno(erro) => {
                // A causa completa fica no log do servidor, nunca no corpo.
                tracing::error!(error = ?erro, "falha interna na API");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "https://lets-rust.dev/problems/interno",
                    "Erro interno",
                    "erro interno".to_owned(),
                    Vec::new(),
                )
            }
        };

        let corpo = ProblemDetails {
            tipo,
            title,
            status: status.as_u16(),
            detail,
            erros,
        };
        // RFC 9457 define o media type application/problem+json.
        let mut resposta = (status, Json(corpo)).into_response();
        resposta.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/problem+json"),
        );
        resposta
    }
}

#[tokio::main]
async fn main() {
    let casos = vec![
        ApiError::Validacao(vec![
            ErroValidacao::SkuVazio,
            ErroValidacao::NomeVazio,
            ErroValidacao::PrecoInvalido,
        ]),
        ApiError::NaoEncontrado,
        ApiError::Conflito("sku já cadastrado".to_owned()),
        ApiError::Interno(Box::new(std::io::Error::other("conexão recusada"))),
    ];

    for erro in casos {
        let resposta = erro.into_response();
        let status = resposta.status().as_u16();
        let corpo = axum::body::to_bytes(resposta.into_body(), 4096)
            .await
            .expect("corpo");
        let texto = String::from_utf8(corpo.to_vec()).expect("utf8");
        println!("{status} {texto}");
    }
}
