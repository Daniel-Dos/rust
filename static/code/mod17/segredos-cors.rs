use std::time::Duration;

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
    fn demonstrativa() -> Self {
        Self {
            database_url: SecretBox::new(Box::new(
                "postgres://catalogo:senha-super-secreta@db/catalogo".to_owned(),
            )),
            jwt_secret: SecretBox::new(Box::new("troque-este-segredo-em-producao".to_owned())),
        }
    }

    fn database_url(&self) -> &str {
        self.database_url.expose_secret()
    }

    fn jwt_secret(&self) -> &str {
        self.jwt_secret.expose_secret()
    }
}

fn politica_cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("https://app.exemplo.com"),
            HeaderValue::from_static("http://localhost:5173"),
        ])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .max_age(Duration::from_secs(600))
}

fn cabecalho(nome: HeaderName, valor: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(nome, HeaderValue::from_static(valor))
}

fn app() -> Router {
    let csp = HeaderName::from_static("content-security-policy");

    Router::new()
        .route(
            "/health",
            get(|| async { Json(json!({"status": "ok"})) }),
        )
        .layer(cabecalho(
            header::X_CONTENT_TYPE_OPTIONS,
            "nosniff",
        ))
        .layer(cabecalho(header::X_FRAME_OPTIONS, "DENY"))
        .layer(cabecalho(header::REFERRER_POLICY, "no-referrer"))
        .layer(cabecalho(header::CACHE_CONTROL, "no-store"))
        .layer(cabecalho(
            csp,
            "default-src 'none'; frame-ancestors 'none'",
        ))
        .layer(SetSensitiveHeadersLayer::new([
            header::AUTHORIZATION,
            header::COOKIE,
        ]))
        .layer(politica_cors())
}

async fn requisicao(metodo: Method, origem: &str, preflight: bool) -> axum::response::Response {
    let mut builder = Request::builder()
        .method(metodo)
        .uri("/health")
        .header(header::ORIGIN, origem);

    if preflight {
        builder = builder
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "content-type");
    }

    app()
        .oneshot(builder.body(Body::empty()).expect("requisicao valida"))
        .await
        .expect("resposta")
}

#[tokio::main]
async fn main() {
    let config = Config::demonstrativa();
    let debug = format!("{config:?}");
    println!(
        "debug oculta segredo: {}",
        !debug.contains("senha-super-secreta") && !debug.contains("troque-este-segredo")
    );
    println!(
        "segredos expostos sob demanda: db={} jwt={}",
        config.database_url().contains("db/catalogo"),
        !config.jwt_secret().is_empty()
    );

    let resposta = requisicao(Method::GET, "https://app.exemplo.com", false).await;
    assert_eq!(resposta.status(), StatusCode::OK);
    let allow_origin = resposta
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("ausente");
    println!("origem permitida: {} | allow-origin={allow_origin}", resposta.status().as_u16());

    let headers = resposta.headers();
    let valor = |nome: HeaderName| {
        headers
            .get(nome)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("ausente")
    };
    println!(
        "headers: {} | {} | {} | {}",
        valor(header::X_CONTENT_TYPE_OPTIONS),
        valor(header::X_FRAME_OPTIONS),
        valor(header::REFERRER_POLICY),
        valor(header::CACHE_CONTROL),
    );

    let bloqueada = requisicao(Method::GET, "https://malicioso.example", false).await;
    let tem_allow = bloqueada
        .headers()
        .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN);
    println!("origem bloqueada: {}", !tem_allow);

    let preflight = requisicao(Method::OPTIONS, "https://app.exemplo.com", true).await;
    let metodos = preflight
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_METHODS)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("ausente");
    println!(
        "preflight: {} | metodos={metodos}",
        preflight.status().as_u16()
    );

    // Corpo de uma resposta real nunca deve virar log sem revisão.
    let corpo = resposta.into_body().collect().await.expect("corpo").to_bytes();
    println!("corpo: {}", String::from_utf8_lossy(&corpo));
}
