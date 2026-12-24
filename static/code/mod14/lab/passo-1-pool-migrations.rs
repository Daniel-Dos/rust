use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

async fn preparar(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::query("TRUNCATE pedidos RESTART IDENTITY")
        .execute(pool)
        .await?;
    sqlx::query(
        r#"INSERT INTO produtos (sku, nome, preco_centavos, estoque, tags)
           VALUES ('SKU-001', 'Camiseta', 4990, 10, '["verao"]'),
                  ('SKU-002', 'Caneca', 2590, 5, '["presente"]'),
                  ('SKU-003', 'Caderno', 1890, 0, '[]')
           ON CONFLICT (sku) DO UPDATE
           SET nome = EXCLUDED.nome,
               preco_centavos = EXCLUDED.preco_centavos,
               estoque = EXCLUDED.estoque,
               tags = EXCLUDED.tags"#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });

    // TODO: configure `max_connections(5)` e `acquire_timeout(3s)`
    // e rode `sqlx::migrate!("./migrations").run(&pool).await?`.
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&url)
        .await?;

    preparar(&pool).await?;

    let migracoes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await?;
    let produtos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM produtos")
        .fetch_one(&pool)
        .await?;

    println!("max_conexoes: {}", pool.options().get_max_connections());
    println!("migracoes: {migracoes}");
    println!("produtos: {produtos}");

    pool.close().await;
    Ok(())
}
