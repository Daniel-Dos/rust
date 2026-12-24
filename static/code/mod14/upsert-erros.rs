use sqlx::postgres::PgPoolOptions;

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
    let pool = PgPoolOptions::new().max_connections(3).connect(&url).await?;

    // Upsert: insere ou atualiza a linha existente pelo conflito em `sku`.
    let upsert = sqlx::query!(
        r#"INSERT INTO produtos (sku, nome, preco_centavos, estoque)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (sku) DO UPDATE
           SET nome = EXCLUDED.nome,
               preco_centavos = EXCLUDED.preco_centavos,
               estoque = EXCLUDED.estoque"#,
        "SKU-001",
        "Camiseta",
        5490_i64,
        10_i32
    )
    .execute(&pool)
    .await;
    imprimir("upsert", upsert.map(|_| ()));

    let duplicado = sqlx::query(
        "INSERT INTO produtos (sku, nome, preco_centavos) \
         VALUES ('SKU-001', 'Duplicada', 1000)",
    )
    .execute(&pool)
    .await;
    imprimir("insert duplicado", duplicado.map(|_| ()));

    let preco_zero = sqlx::query!(
        r#"INSERT INTO produtos (sku, nome, preco_centavos)
           VALUES ($1, $2, $3)
           ON CONFLICT (sku) DO UPDATE
           SET nome = EXCLUDED.nome, preco_centavos = EXCLUDED.preco_centavos"#,
        "SKU-002",
        "Caneca",
        0_i64
    )
    .execute(&pool)
    .await;
    imprimir("preco zero", preco_zero.map(|_| ()));

    let estoque_negativo = sqlx::query!(
        r#"INSERT INTO produtos (sku, nome, preco_centavos, estoque)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (sku) DO UPDATE SET estoque = EXCLUDED.estoque"#,
        "SKU-002",
        "Caneca",
        2590_i64,
        -1_i32
    )
    .execute(&pool)
    .await;
    imprimir("estoque negativo", estoque_negativo.map(|_| ()));

    let pedido_orfao = sqlx::query(
        "INSERT INTO pedidos (sku, quantidade) VALUES ('SKU-999', 1)",
    )
    .execute(&pool)
    .await;
    imprimir("pedido sku-999", pedido_orfao.map(|_| ()));

    let preco_atual: i64 = sqlx::query_scalar(
        "SELECT preco_centavos FROM produtos WHERE sku = 'SKU-001'",
    )
    .fetch_one(&pool)
    .await?;
    println!("SKU-001: {preco_atual} centavos");

    pool.close().await;
    Ok(())
}
