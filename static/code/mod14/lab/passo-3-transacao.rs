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

async fn criar_pedido(
    pool: &PgPool,
    sku: &str,
    quantidade: i32,
) -> anyhow::Result<(i64, i32)> {
    // TODO: abra uma transação, trave a linha com `SELECT ... FOR UPDATE`,
    // valide o estoque, atualize `produtos`, insira em `pedidos` com
    // `RETURNING id` e faça commit. Em erro, deixe o drop fazer rollback.
    let _ = (pool, sku, quantidade);
    anyhow::bail!("TODO: implemente criar_pedido")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(5).connect(&url).await?;

    preparar(&pool).await?;

    match criar_pedido(&pool, "SKU-001", 2).await {
        Ok((id, estoque)) => println!("ok: pedido {id}, estoque {estoque}"),
        Err(erro) => println!("erro: {erro}"),
    }

    match criar_pedido(&pool, "SKU-003", 1).await {
        Ok((id, estoque)) => println!("ok: pedido {id}, estoque {estoque}"),
        Err(erro) => println!("erro: {erro}"),
    }

    let pedidos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pedidos")
        .fetch_one(&pool)
        .await?;
    println!("pedidos criados: {pedidos}");

    pool.close().await;
    Ok(())
}
