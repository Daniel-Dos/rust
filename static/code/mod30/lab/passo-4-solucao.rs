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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@127.0.0.1:5432/catalogo".to_owned());
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());

    println!("passo 4: integracao isolada");

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await?;
    // O nome do schema vem de pid e nanos, nunca de entrada do usuario.
    // Por isso o AssertSqlSafe e auditavel; dados vao sempre em bind.
    let schema = format!("lab10_{}", sufixo());
    let sku = format!("SKU-{}", sufixo());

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
    println!("postgres: produto lido preco={preco}");

    let client = redis::Client::open(redis_url)?;
    let mut con = client.get_connection_manager().await?;
    let chave = format!("lab10:{}", sufixo());
    let _: () = con.set_ex(&chave, &sku, 30).await?;
    let lido: Option<String> = con.get(&chave).await?;
    assert_eq!(lido.as_deref(), Some(sku.as_str()));
    let removidas: usize = con.del(&chave).await?;
    assert_eq!(removidas, 1);
    println!("redis: chave removida={removidas}");

    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&pool)
        .await?;
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.schemata WHERE schema_name = $1)",
    )
    .bind(&schema)
    .fetch_one(&pool)
    .await?;
    assert!(!existe);
    println!("limpeza: schema removido={}", !existe);

    Ok(())
}
