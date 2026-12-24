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
    let mut tx = pool.begin().await?;

    // `FOR UPDATE` trava a linha até o commit ou rollback.
    let estoque: Option<i32> = sqlx::query_scalar!(
        "SELECT estoque FROM produtos WHERE sku = $1 FOR UPDATE",
        sku
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(estoque) = estoque else {
        anyhow::bail!("sku inexistente: {sku}");
    };
    if estoque < quantidade {
        anyhow::bail!("estoque insuficiente para {sku}");
    }

    let restante = estoque - quantidade;
    sqlx::query!(
        "UPDATE produtos SET estoque = $1 WHERE sku = $2",
        restante,
        sku
    )
    .execute(&mut *tx)
    .await?;

    let pedido_id: i64 = sqlx::query_scalar!(
        "INSERT INTO pedidos (sku, quantidade) VALUES ($1, $2) RETURNING id",
        sku,
        quantidade
    )
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((pedido_id, restante))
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
