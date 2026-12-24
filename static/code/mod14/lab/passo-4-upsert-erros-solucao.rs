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
    let Some(db) = erro.as_database_error() else {
        return (500, "erro interno");
    };

    match (db.code().as_deref(), db.constraint()) {
        (Some("23505"), Some("produtos_pkey")) => (409, "sku ja cadastrado"),
        (Some("23503"), Some("pedidos_sku_fk")) => (422, "sku inexistente"),
        (Some("23514"), Some("produtos_preco_positivo")) => {
            (422, "preco deve ser positivo")
        }
        (Some("23514"), Some("produtos_estoque_nao_negativo")) => {
            (422, "estoque nao pode ser negativo")
        }
        (Some("40001") | Some("40P01"), _) => {
            (503, "conflito de concorrencia, tente novamente")
        }
        _ => (500, "erro interno"),
    }
}

async fn salvar_produto(
    pool: &PgPool,
    sku: &str,
    nome: &str,
    preco_centavos: i64,
    estoque: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"INSERT INTO produtos (sku, nome, preco_centavos, estoque)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (sku) DO UPDATE
           SET nome = EXCLUDED.nome,
               preco_centavos = EXCLUDED.preco_centavos,
               estoque = EXCLUDED.estoque"#,
        sku,
        nome,
        preco_centavos,
        estoque
    )
    .execute(pool)
    .await?;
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
