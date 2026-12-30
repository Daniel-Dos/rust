//! Testes de integracao contra Postgres e Redis reais.
//!
//! Rode com os servicos de pe e a feature ligada:
//!     cargo test --features integration --test integracao-infra
//!
//! Cada teste usa um sufixo unico. O Postgres ganha um schema proprio e o
//! Redis ganha um prefixo de chave proprio, ambos removidos no fim.

use std::time::{SystemTime, UNIX_EPOCH};

use redis::AsyncCommands;
use sqlx::postgres::PgPoolOptions;

fn sufixo() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("relogio do sistema")
        .as_nanos();
    format!("{}_{nanos}", std::process::id())
}

#[tokio::test]
async fn produto_isolado_em_schema_proprio() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@127.0.0.1:5432/catalogo".to_owned());
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await?;

    // O nome do schema vem de pid e nanos, nunca de entrada do usuario.
    // Por isso o AssertSqlSafe e auditavel; dados vao sempre em bind.
    let schema = format!("teste_{}", sufixo());
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&pool)
        .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE TABLE {schema}.produtos (
            sku TEXT PRIMARY KEY,
            preco_centavos BIGINT NOT NULL
        )"
    )))
    .execute(&pool)
    .await?;

    let sku = format!("SKU-{}", sufixo());
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {schema}.produtos (sku, preco_centavos) VALUES ($1, $2)"
    )))
    .bind(&sku)
    .bind(12_990_i64)
    .execute(&pool)
    .await?;

    let preco: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT preco_centavos FROM {schema}.produtos WHERE sku = $1"
    )))
    .bind(&sku)
    .fetch_one(&pool)
    .await?;
    assert_eq!(preco, 12_990);

    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&pool)
        .await?;
    Ok(())
}

#[tokio::test]
async fn chave_de_teste_removida_sem_flush() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let client = redis::Client::open(url)?;
    let mut con = client.get_connection_manager().await?;

    let chave = format!("teste:infra:{}", sufixo());
    let _: () = con.set_ex(&chave, "SKU-010", 30).await?;

    let lido: Option<String> = con.get(&chave).await?;
    assert_eq!(lido.as_deref(), Some("SKU-010"));

    let removidas: usize = con.del(&chave).await?;
    assert_eq!(removidas, 1);
    Ok(())
}
