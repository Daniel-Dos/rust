use std::sync::Arc;

use anyhow::{Context, Result};
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    Json, Router,
    body::Body,
    extract::{FromRequestParts, State},
    http::{Request, StatusCode, header, request::Parts},
    routing::get,
};
use http_body_util::BodyExt;
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Papel {
    Admin,
    Usuario,
}

impl Papel {
    fn parse(valor: &str) -> Option<Self> {
        match valor {
            "admin" => Some(Self::Admin),
            "usuario" => Some(Self::Usuario),
            _ => None,
        }
    }

    fn texto(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Usuario => "usuario",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    papel: Papel,
    iss: String,
    aud: String,
    exp: usize,
}

#[derive(Debug, Deserialize)]
struct LoginDto {
    usuario: String,
    senha: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CriarProdutoDto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Clone)]
struct Estado {
    pool: PgPool,
    decodificacao: Arc<DecodingKey>,
    codificacao: Arc<EncodingKey>,
    hash_falso: Arc<String>,
}

type Rejeicao = (StatusCode, Json<Value>);

fn erro(status: StatusCode, mensagem: &str) -> Rejeicao {
    (status, Json(json!({ "erro": mensagem })))
}

fn gerar_hash(senha: &str) -> String {
    Argon2::default()
        .hash_password(senha.as_bytes())
        .expect("gerar hash")
        .to_string()
}

fn verificar(senha: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(senha.as_bytes(), &parsed)
        .is_ok()
}

#[derive(Debug)]
struct Autenticado {
    usuario: String,
    papel: Papel,
}

impl FromRequestParts<Estado> for Autenticado {
    type Rejection = Rejeicao;

    async fn from_request_parts(
        parts: &mut Parts,
        estado: &Estado,
    ) -> std::result::Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|valor| valor.to_str().ok())
            .and_then(|valor| valor.strip_prefix("Bearer "))
            .ok_or_else(|| erro(StatusCode::UNAUTHORIZED, "token ausente"))?;

        let mut validacao = Validation::new(Algorithm::HS256);
        validacao.set_issuer(&["catalogo-api"]);
        validacao.set_audience(&["catalogo-web"]);
        validacao.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);

        let dados = decode::<Claims>(token, &estado.decodificacao, &validacao)
            .map_err(|_| erro(StatusCode::UNAUTHORIZED, "token invalido"))?;

        Ok(Self {
            usuario: dados.claims.sub,
            papel: dados.claims.papel,
        })
    }
}

async fn login(
    State(estado): State<Estado>,
    Json(dto): Json<LoginDto>,
) -> std::result::Result<Json<Value>, Rejeicao> {
    let registro: Option<(String, String)> = sqlx::query_as(
        "SELECT senha_hash, papel FROM lab_seg.usuarios WHERE usuario = $1",
    )
    .bind(&dto.usuario)
    .fetch_optional(&estado.pool)
    .await
    .map_err(|_| erro(StatusCode::INTERNAL_SERVER_ERROR, "erro interno"))?;

    let Some((hash, papel_texto)) = registro else {
        let _ = verificar(&dto.senha, &estado.hash_falso);
        return Err(erro(StatusCode::UNAUTHORIZED, "credenciais invalidas"));
    };

    if !verificar(&dto.senha, &hash) {
        return Err(erro(StatusCode::UNAUTHORIZED, "credenciais invalidas"));
    }
    let papel = Papel::parse(&papel_texto)
        .ok_or_else(|| erro(StatusCode::INTERNAL_SERVER_ERROR, "erro interno"))?;

    let claims = Claims {
        sub: dto.usuario,
        papel,
        iss: "catalogo-api".to_owned(),
        aud: "catalogo-web".to_owned(),
        exp: get_current_timestamp() as usize + 3600,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        estado.codificacao.as_ref(),
    )
    .map_err(|_| erro(StatusCode::INTERNAL_SERVER_ERROR, "erro interno"))?;

    Ok(Json(json!({
        "token": token,
        "tipo": "Bearer",
        "expira_em_segundos": 3600
    })))
}

async fn listar_produtos(auth: Autenticado) -> Json<Value> {
    Json(json!({
        "usuario": auth.usuario,
        "papel": auth.papel.texto(),
        "produtos": []
    }))
}

async fn criar_produto(
    auth: Autenticado,
    Json(dto): Json<CriarProdutoDto>,
) -> std::result::Result<(StatusCode, Json<Value>), Rejeicao> {
    if auth.papel != Papel::Admin {
        return Err(erro(StatusCode::FORBIDDEN, "permissao insuficiente"));
    }
    if dto.preco_centavos <= 0 {
        return Err(erro(StatusCode::UNPROCESSABLE_ENTITY, "preco deve ser maior que zero"));
    }
    Ok((
        StatusCode::CREATED,
        Json(json!({ "sku": dto.sku, "nome": dto.nome, "criado_por": auth.usuario })),
    ))
}

async fn chamar(
    app: &Router,
    metodo: &str,
    uri: &str,
    token: Option<&str>,
    corpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(metodo).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = match corpo {
        Some(valor) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(valor.to_string())
        }
        None => Body::empty(),
    };
    let resposta = app
        .clone()
        .oneshot(builder.body(body).expect("requisicao"))
        .await
        .expect("resposta");
    let status = resposta.status();
    let bytes = resposta
        .into_body()
        .collect()
        .await
        .expect("corpo")
        .to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn login_http(app: &Router, usuario: &str, senha: &str) -> (StatusCode, Value) {
    chamar(
        app,
        "POST",
        "/login",
        None,
        Some(json!({ "usuario": usuario, "senha": senha })),
    )
    .await
}

async fn preparar_banco(pool: &PgPool) -> Result<()> {
    sqlx::raw_sql(
        "CREATE SCHEMA IF NOT EXISTS lab_seg;
         CREATE TABLE IF NOT EXISTS lab_seg.usuarios (
             usuario TEXT PRIMARY KEY,
             senha_hash TEXT NOT NULL,
             papel TEXT NOT NULL CHECK (papel IN ('admin', 'usuario'))
         );
         DELETE FROM lab_seg.usuarios WHERE usuario IN ('maria', 'joao');",
    )
    .execute(pool)
    .await
    .context("preparar usuarios")?;

    for (usuario, senha, papel) in [
        ("maria", "senha-da-maria", "admin"),
        ("joao", "senha-do-joao", "usuario"),
    ] {
        sqlx::query(
            "INSERT INTO lab_seg.usuarios (usuario, senha_hash, papel) VALUES ($1, $2, $3)",
        )
        .bind(usuario)
        .bind(gerar_hash(senha))
        .bind(papel)
        .execute(pool)
        .await
        .context("inserir usuario")?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned());
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await?;
    preparar_banco(&pool).await?;

    let segredo = b"chave-de-laboratorio-com-32-bytes";
    let estado = Estado {
        pool,
        decodificacao: Arc::new(DecodingKey::from_secret(segredo).expect("decoding key")),
        codificacao: Arc::new(EncodingKey::from_secret(segredo).expect("encoding key")),
        hash_falso: Arc::new(gerar_hash("senha-que-nao-existe")),
    };
    let app = Router::new()
        .route("/login", axum::routing::post(login))
        .route("/produtos", get(listar_produtos).post(criar_produto))
        .with_state(estado);

    let (status, corpo) = login_http(&app, "maria", "senha-da-maria").await;
    let token_admin = corpo["token"].as_str().expect("token admin").to_owned();
    println!("login admin: {}", status.as_u16());

    let (status, corpo) = login_http(&app, "joao", "senha-do-joao").await;
    let token_usuario = corpo["token"].as_str().expect("token usuario").to_owned();
    println!("login usuario: {}", status.as_u16());

    let (status, corpo) = login_http(&app, "maria", "senha-errada").await;
    println!("senha errada: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = login_http(&app, "ninguem", "qualquer").await;
    println!("usuario inexistente: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let produto = Some(json!({
        "sku": "SKU-300",
        "nome": "Webcam",
        "precoCentavos": 15990
    }));

    let (status, corpo) = chamar(&app, "POST", "/produtos", None, produto.clone()).await;
    println!("produto sem token: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) =
        chamar(&app, "POST", "/produtos", Some(&token_usuario), produto.clone()).await;
    println!(
        "produto com usuario comum: {} | {}",
        status.as_u16(),
        corpo["erro"].as_str().unwrap_or("")
    );

    let (status, corpo) =
        chamar(&app, "POST", "/produtos", Some(&token_admin), produto).await;
    println!("produto com admin: {} | {corpo}", status.as_u16());

    let mut adulterado = token_admin.clone();
    let pos = adulterado.rfind('.').expect("assinatura") + 2;
    let novo = if adulterado.as_bytes()[pos] == b'A' { "B" } else { "A" };
    adulterado.replace_range(pos..pos + 1, novo);
    let (status, corpo) = chamar(&app, "POST", "/produtos", Some(&adulterado), None).await;
    println!("token adulterado: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = chamar(&app, "GET", "/produtos", Some(&token_admin), None).await;
    println!(
        "admin listou: {} | usuario={} papel={}",
        status.as_u16(),
        corpo["usuario"].as_str().unwrap_or(""),
        corpo["papel"].as_str().unwrap_or("")
    );
    Ok(())
}
