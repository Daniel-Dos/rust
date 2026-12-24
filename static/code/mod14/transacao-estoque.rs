use sqlx::{PgPool, postgres::PgPoolOptions};

/// Baixa o estoque e cria o pedido na mesma transação.
/// Devolve `(id_do_pedido, estoque_restante)`.
async fn criar_pedido(
    pool: &PgPool,
    sku: &str,
    quantidade: i32,
) -> anyhow::Result<(i64, i32)> {
    let mut tx = pool.begin().await?;

    // O UPDATE condicional só encontra a linha se houver estoque suficiente.
    let estoque_restante: Option<i32> = sqlx::query_scalar!(
        r#"UPDATE produtos
           SET estoque = estoque - $1
           WHERE sku = $2 AND estoque >= $1
           RETURNING estoque"#,
        quantidade,
        sku
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(estoque_restante) = estoque_restante else {
        // Sem commit, o `tx` cai no drop e o Postgres faz ROLLBACK.
        anyhow::bail!("estoque insuficiente para {sku}");
    };

    let pedido_id: i64 = sqlx::query_scalar!(
        r#"INSERT INTO pedidos (sku, quantidade)
           VALUES ($1, $2)
           RETURNING id"#,
        sku,
        quantidade
    )
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((pedido_id, estoque_restante))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(3).connect(&url).await?;

    match criar_pedido(&pool, "SKU-001", 3).await {
        Ok((id, estoque)) => println!("ok: pedido {id}, estoque restante {estoque}"),
        Err(erro) => println!("erro: {erro}"),
    }

    match criar_pedido(&pool, "SKU-003", 1).await {
        Ok((id, estoque)) => println!("ok: pedido {id}, estoque restante {estoque}"),
        Err(erro) => println!("erro: {erro}"),
    }

    let pedidos_caderno: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pedidos WHERE sku = 'SKU-003'",
    )
    .fetch_one(&pool)
    .await?;
    println!("pedidos de SKU-003: {pedidos_caderno}");

    pool.close().await;
    Ok(())
}
