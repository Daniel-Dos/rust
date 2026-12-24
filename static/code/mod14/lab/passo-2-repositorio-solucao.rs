use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};

#[derive(Debug, FromRow)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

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

async fn listar_produtos(pool: &PgPool) -> anyhow::Result<Vec<Produto>> {
    let produtos = sqlx::query_as!(
        Produto,
        r#"SELECT sku, nome, preco_centavos FROM produtos ORDER BY sku"#
    )
    .fetch_all(pool)
    .await?;
    Ok(produtos)
}

async fn buscar_por_sku(
    pool: &PgPool,
    sku: &str,
) -> anyhow::Result<Option<Produto>> {
    let produto = sqlx::query_as!(
        Produto,
        r#"SELECT sku, nome, preco_centavos FROM produtos WHERE sku = $1"#,
        sku
    )
    .fetch_optional(pool)
    .await?;
    Ok(produto)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(5).connect(&url).await?;

    preparar(&pool).await?;

    let produtos = listar_produtos(&pool).await?;
    let skus: Vec<&str> = produtos.iter().map(|p| p.sku.as_str()).collect();
    println!("produtos: {} [{}]", produtos.len(), skus.join(", "));

    match buscar_por_sku(&pool, "SKU-002").await? {
        Some(p) => println!("SKU-002: {} ({} centavos)", p.nome, p.preco_centavos),
        None => println!("SKU-002: nao encontrado"),
    }

    match buscar_por_sku(&pool, "SKU-999").await? {
        Some(p) => println!("SKU-999: {} ({} centavos)", p.nome, p.preco_centavos),
        None => println!("SKU-999: nao encontrado"),
    }

    pool.close().await;
    Ok(())
}
