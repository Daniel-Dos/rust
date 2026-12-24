use std::time::Duration;

use anyhow::Result;
use axum::{
    Json, Router,
    body::Body,
    http::{
        HeaderName, HeaderValue, Method, Request, StatusCode,
        header::{self},
    },
    routing::get,
};
use http_body_util::BodyExt;
use secrecy::{ExposeSecret, SecretBox};
use serde_json::json;
use tower::ServiceExt;
use tower_http::{
    cors::CorsLayer,
    sensitive_headers::SetSensitiveHeadersLayer,
    set_header::SetResponseHeaderLayer,
};

#[derive(Debug)]
struct Config {
    database_url: SecretBox<String>,
    jwt_secret: SecretBox<String>,
}

impl Config {
    fn carregar() -> Self {
        Self {
            database_url: SecretBox::new(Box::new(
                "postgres://catalogo:senha-de-lab@localhost:5432/catalogo".to_owned(),
            )),
            jwt_secret: SecretBox::new(Box::new(
                "segredo-de-laboratorio-com-32-bytes".to_owned(),
            )),
        }
    }

    fn database_url(&self) -> &str {
        self.database_url.expose_secret()
    }

    fn jwt_secret(&self) -> &str {
        self.jwt_secret.expose_secret()
    }
}

fn cabecalho(nome: HeaderName, valor: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(nome, HeaderValue::from_static(valor))
}

fn app() -> Router {
    let csp = HeaderName::from_static("content-security-policy");
    let cors = CorsLayer::new()
        .allow_origin([HeaderValue::from_static("https://app.exemplo.com")])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .max_age(Duration::from_secs(600));

    Router::new()
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/produtos", get(|| async { Json(json!([])) }))
        .layer(cabecalho(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(cabecalho(header::X_FRAME_OPTIONS, "DENY"))
        .layer(cabecalho(header::REFERRER_POLICY, "no-referrer"))
        .layer(cabecalho(header::CACHE_CONTROL, "no-store"))
        .layer(cabecalho(csp, "default-src 'none'; frame-ancestors 'none'"))
        .layer(SetSensitiveHeadersLayer::new([
            header::AUTHORIZATION,
            header::COOKIE,
        ]))
        .layer(cors)
}

async fn requisicao(metodo: Method, origem: &str, preflight: bool) -> axum::response::Response {
    let mut builder = Request::builder()
        .method(metodo)
        .uri("/produtos")
        .header(header::ORIGIN, origem);
    if preflight {
        builder = builder
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type");
    }
    app()
        .oneshot(builder.body(Body::empty()).expect("requisicao"))
        .await
        .expect("resposta")
}

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::carregar();
    let debug = format!("{config:?}");
    println!(
        "debug oculta segredo: {}",
        !debug.contains("senha-de-lab") && !debug.contains("segredo-de-laboratorio")
    );
    println!(
        "segredos expostos sob demanda: db={} jwt={}",
        config.database_url().contains("localhost:5432"),
        config.jwt_secret().starts_with("segredo-de-laboratorio")
    );

    let resposta = requisicao(Method::GET, "https://app.exemplo.com", false).await;
    assert_eq!(resposta.status(), StatusCode::OK);
    let valor = |resposta: &axum::response::Response, nome: HeaderName| {
        resposta
            .headers()
            .get(nome)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("ausente")
            .to_owned()
    };
    println!(
        "origem permitida: {} | allow-origin={}",
        resposta.status().as_u16(),
        valor(&resposta, header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
    println!(
        "headers: {} | {} | {} | {} | {}",
        valor(&resposta, header::X_CONTENT_TYPE_OPTIONS),
        valor(&resposta, header::X_FRAME_OPTIONS),
        valor(&resposta, header::REFERRER_POLICY),
        valor(&resposta, header::CACHE_CONTROL),
        valor(&resposta, HeaderName::from_static("content-security-policy")),
    );

    let bloqueada = requisicao(Method::GET, "https://malicioso.example", false).await;
    println!(
        "origem bloqueada: sem allow-origin={}",
        !bloqueada
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );

    let preflight = requisicao(Method::OPTIONS, "https://app.exemplo.com", true).await;
    println!(
        "preflight: {} | metodos={} | headers={}",
        preflight.status().as_u16(),
        valor(&preflight, header::ACCESS_CONTROL_ALLOW_METHODS),
        valor(&preflight, header::ACCESS_CONTROL_ALLOW_HEADERS),
    );

    let corpo = resposta.into_body().collect().await?.to_bytes();
    println!("corpo: {}", String::from_utf8_lossy(&corpo));
    Ok(())
}
