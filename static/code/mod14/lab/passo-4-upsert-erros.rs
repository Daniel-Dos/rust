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

fn mapear_erro(erro: sqlx::Error) -> (u16, &'static str) {
    // TODO: use `erro.as_database_error()` e `code()`/`constraint()` para
    // traduzir 23505, 23503, 23514, 40001 e 40P01.
    let _ = erro;
    (500, "erro interno")
}

async fn salvar_produto(
    pool: &PgPool,
    sku: &str,
    nome: &str,
    preco_centavos: i64,
    estoque: i32,
) -> Result<(), sqlx::Error> {
    // TODO: faça um upsert com `ON CONFLICT (sku) DO UPDATE`.
    let _ = (pool, sku, nome, preco_centavos, estoque);
    Ok(())
}

fn imprimir(caso: &str, resultado: Result<(), sqlx::Error>) {
    match resultado {
        Ok(()) => println!("{caso}: ok"),
        Err(erro) => {
            let (status, mensagem) = mapear_erro(erro);
            println!("{caso}: {status} {mensagem}");
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });
    let pool = PgPoolOptions::new().max_connections(5).connect(&url).await?;

    preparar(&pool).await?;

    imprimir(
        "upsert",
        salvar_produto(&pool, "SKU-001", "Camiseta", 5490, 10).await,
    );

    let duplicado = sqlx::query(
        "INSERT INTO produtos (sku, nome, preco_centavos) \
         VALUES ('SKU-001', 'Duplicada', 1000)",
    )
    .execute(&pool)
    .await;
    imprimir("insert duplicado", duplicado.map(|_| ()));

    imprimir(
        "preco invalido",
        salvar_produto(&pool, "SKU-002", "Caneca", 0, 5).await,
    );

    let orfao = sqlx::query(
        "INSERT INTO pedidos (sku, quantidade) VALUES ('SKU-999', 1)",
    )
    .execute(&pool)
    .await;
    imprimir("pedido orfao", orfao.map(|_| ()));

    pool.close().await;
    Ok(())
}
