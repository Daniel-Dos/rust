use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};

#[derive(Debug, FromRow)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Em produção a URL vem do ambiente; aqui há um padrão só para desenvolvimento.
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    // No Postgres o placeholder é `$1`, não `?`.
    let produtos: Vec<Produto> = sqlx::query_as(
        "SELECT sku, nome, preco_centavos FROM produtos ORDER BY sku",
    )
    .fetch_all(&pool)
    .await?;

    for p in &produtos {
        println!("{} | {} | {} centavos", p.sku, p.nome, p.preco_centavos);
    }

    pool.close().await;
    Ok(())
}
