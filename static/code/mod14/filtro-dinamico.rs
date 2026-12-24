use sqlx::{FromRow, PgPool, Postgres, postgres::PgPoolOptions, query_builder::QueryBuilder};

#[derive(Debug, FromRow)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

async fn listar(
    pool: &PgPool,
    ordenar_por: &str,
    apenas_com_estoque: bool,
) -> anyhow::Result<Vec<Produto>> {
    // A ordenação vem de uma allowlist, nunca do texto do usuário.
    let ordem = match ordenar_por {
        "nome" => "nome",
        "preco" => "preco_centavos",
        _ => "sku",
    };

    let mut qb: QueryBuilder<Postgres> =
        QueryBuilder::new("SELECT sku, nome, preco_centavos FROM produtos");
    if apenas_com_estoque {
        qb.push(" WHERE estoque > 0");
    }
    qb.push(" ORDER BY ").push(ordem);

    let produtos = qb.build_query_as::<Produto>().fetch_all(pool).await?;
    Ok(produtos)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(3).connect(&url).await?;

    for p in listar(&pool, "preco", true).await? {
        println!("{} | {} | {}", p.sku, p.nome, p.preco_centavos);
    }

    pool.close().await;
    Ok(())
}
