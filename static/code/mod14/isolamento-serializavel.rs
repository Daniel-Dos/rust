use sqlx::{PgPool, postgres::PgPoolOptions};

async fn ler_estoque_serializavel(pool: &PgPool, sku: &str) -> anyhow::Result<i32> {
    // `begin_with` troca o BEGIN padrão pelo comando informado.
    let mut tx = pool
        .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
        .await?;

    let nivel: String =
        sqlx::query_scalar("SELECT current_setting('transaction_isolation')")
            .fetch_one(&mut *tx)
            .await?;
    println!("nivel: {nivel}");

    let estoque: i32 = sqlx::query_scalar("SELECT estoque FROM produtos WHERE sku = $1")
        .bind(sku)
        .fetch_one(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(estoque)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(3).connect(&url).await?;

    let estoque = ler_estoque_serializavel(&pool, "SKU-002").await?;
    println!("SKU-002: {estoque} em estoque");

    pool.close().await;
    Ok(())
}
