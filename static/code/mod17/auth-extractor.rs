use std::sync::Arc;

use axum::{
    Json, Router,
    body::Body,
    extract::FromRequestParts,
    http::{Request, StatusCode, header, request::Parts},
    routing::get,
};
use http_body_util::BodyExt;
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower::ServiceExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Papel {
    Admin,
    Usuario,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    // sub = quem e o usuario; papel = o que pode fazer; iss/aud = quem
    // emitiu e para quem o token vale; exp = quando expira (timestamp UTC).
    sub: String,
    papel: Papel,
    iss: String,
    aud: String,
    exp: usize,
}

#[derive(Clone)]
struct Estado {
    chave: Arc<DecodingKey>,
}

#[derive(Debug)]
struct Autenticado {
    usuario: String,
    papel: Papel,
}

type Rejeicao = (StatusCode, Json<Value>);

fn erro(status: StatusCode, mensagem: &str) -> Rejeicao {
    (status, Json(json!({ "erro": mensagem })))
}

impl FromRequestParts<Estado> for Autenticado {
    type Rejection = Rejeicao;

    async fn from_request_parts(
        parts: &mut Parts,
        estado: &Estado,
    ) -> Result<Self, Self::Rejection> {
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

        // decode confere a assinatura com a chave secreta e valida
        // algoritmo, iss, aud, exp e claims obrigatorias. Qualquer falha
        // vira o mesmo 401 generico para o cliente.
        let dados = decode::<Claims>(token, &estado.chave, &validacao)
            .map_err(|_| erro(StatusCode::UNAUTHORIZED, "token invalido"))?;

        Ok(Self {
            usuario: dados.claims.sub,
            papel: dados.claims.papel,
        })
    }
}

async fn listar_produtos(auth: Autenticado) -> Json<Value> {
    Json(json!({
        "usuario": auth.usuario,
        "papel": auth.papel,
        "produtos": []
    }))
}

async fn criar_produto(
    auth: Autenticado,
) -> Result<(StatusCode, Json<Value>), Rejeicao> {
    if auth.papel != Papel::Admin {
        return Err(erro(StatusCode::FORBIDDEN, "permissao insuficiente"));
    }
    Ok((
        StatusCode::CREATED,
        Json(json!({ "sku": "SKU-300", "criado_por": auth.usuario })),
    ))
}

fn emitir_token(codificacao: &EncodingKey, sub: &str, papel: Papel, exp: usize) -> String {
    // 1. Claims viram o payload JSON.
    // 2. Header::new fixa o algoritmo HS256.
    // 3. encode assina header.payload com o segredo e devolve
    //    header.payload.assinatura em base64url.
    let claims = Claims {
        sub: sub.to_owned(),
        papel,
        iss: "catalogo-api".to_owned(),
        aud: "catalogo-web".to_owned(),
        exp,
    };
    encode(&Header::new(Algorithm::HS256), &claims, codificacao).expect("emitir token")
}

async fn chamar(
    app: &Router,
    metodo: &str,
    token: Option<&str>,
    com_corpo: bool,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(metodo).uri("/produtos");
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if com_corpo {
        builder = builder
            .header(header::CONTENT_TYPE, "application/json");
    }
    let corpo = if com_corpo {
        Body::from(r#"{"sku":"SKU-300","nome":"Webcam","precoCentavos":15990}"#)
    } else {
        Body::empty()
    };

    let resposta = app
        .clone()
        .oneshot(builder.body(corpo).expect("requisicao valida"))
        .await
        .expect("resposta");
    let status = resposta.status();
    let bytes = resposta
        .into_body()
        .collect()
        .await
        .expect("corpo")
        .to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::main]
async fn main() {
    let segredo = b"chave-de-demonstracao-com-32-bytes";
    let estado = Estado {
        chave: Arc::new(DecodingKey::from_secret(segredo).expect("chave de validacao")),
    };
    let codificacao = EncodingKey::from_secret(segredo).expect("chave de assinatura");
    let app = Router::new()
        .route("/produtos", get(listar_produtos).post(criar_produto))
        .with_state(estado);

    let agora = get_current_timestamp() as usize;
    let token_usuario = emitir_token(&codificacao, "joao", Papel::Usuario, agora + 3600);
    let token_admin = emitir_token(&codificacao, "maria", Papel::Admin, agora + 3600);
    let token_expirado = emitir_token(&codificacao, "maria", Papel::Admin, agora - 3600);

    let (status, corpo) = chamar(&app, "GET", None, false).await;
    println!("sem token: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = chamar(&app, "POST", Some(&token_usuario), true).await;
    println!("usuario comum em rota admin: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = chamar(&app, "POST", Some(&token_admin), true).await;
    println!("admin criou produto: {} | {corpo}", status.as_u16());

    let mut adulterado = token_admin.clone();
    let pos = adulterado.rfind('.').expect("assinatura") + 2;
    let novo = if adulterado.as_bytes()[pos] == b'A' { "B" } else { "A" };
    adulterado.replace_range(pos..pos + 1, novo);
    let (status, corpo) = chamar(&app, "POST", Some(&adulterado), true).await;
    println!("token adulterado: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = chamar(&app, "POST", Some(&token_expirado), true).await;
    println!("token expirado: {} | {}", status.as_u16(), corpo["erro"].as_str().unwrap_or(""));

    let (status, corpo) = chamar(&app, "GET", Some(&token_admin), false).await;
    println!(
        "admin listou: {} | usuario={} papel={}",
        status.as_u16(),
        corpo["usuario"].as_str().unwrap_or(""),
        corpo["papel"].as_str().unwrap_or("")
    );
}
