use sqlx::{FromRow, postgres::PgPoolOptions};

#[derive(Debug, FromRow)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
    estoque: i32,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(3).connect(&url).await?;

    let minimo = 2_000_i64;
    // `query_as!` conversa com o banco no build e gera um tipo verificando
    // colunas, tipos e nulabilidade contra o schema real.
    let produtos = sqlx::query_as!(
        Produto,
        r#"SELECT sku, nome, preco_centavos, estoque
           FROM produtos
           WHERE preco_centavos >= $1
           ORDER BY sku"#,
        minimo
    )
    .fetch_all(&pool)
    .await?;

    for p in &produtos {
        println!(
            "{}: {}, {} centavos (estoque {})",
            p.sku, p.nome, p.preco_centavos, p.estoque
        );
    }

    // `query!` devolve uma struct anônima com o nome de cada coluna.
    let total = sqlx::query!("SELECT COUNT(*) AS total FROM produtos")
        .fetch_one(&pool)
        .await?
        .total
        .unwrap_or(0);
    println!("total: {total}");

    let sem_estoque = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM produtos WHERE estoque = 0"
    )
    .fetch_one(&pool)
    .await?
    .unwrap_or(0);
    println!("sem estoque: {sem_estoque}");

    pool.close().await;
    Ok(())
}
