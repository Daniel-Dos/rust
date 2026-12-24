use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};

#[derive(Serialize, Deserialize)]
struct Mensagem<T> {
    id: String,
    correlation_id: String,
    payload: T,
}

#[derive(Serialize, Deserialize)]
struct ComandoImportacao {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

async fn registrar_inbox(
    tx: &mut Transaction<'_, Postgres>,
    mensagem_id: &str,
) -> anyhow::Result<bool> {
    let inserida = sqlx::query_scalar::<_, String>(
        r#"
        INSERT INTO mensagens_processadas (mensagem_id)
        VALUES ($1)
        ON CONFLICT (mensagem_id) DO NOTHING
        RETURNING mensagem_id
        "#,
    )
    .bind(mensagem_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(inserida.is_some())
}

async fn processar_importacao(
    pool: &PgPool,
    mensagem: &Mensagem<ComandoImportacao>,
) -> anyhow::Result<bool> {
    // Inbox e efeito na mesma transação: ou ambos commitam, ou nenhum.
    let mut tx = pool.begin().await?;
    if !registrar_inbox(&mut tx, &mensagem.id).await? {
        tx.commit().await?;
        return Ok(false);
    }

    sqlx::query(
        r#"
        INSERT INTO produtos (sku, nome, preco_centavos)
        VALUES ($1, $2, $3)
        ON CONFLICT (sku) DO UPDATE
        SET nome = EXCLUDED.nome,
            preco_centavos = EXCLUDED.preco_centavos
        "#,
    )
    .bind(&mensagem.payload.sku)
    .bind(&mensagem.payload.nome)
    .bind(mensagem.payload.preco_centavos)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    tracing::info!(
        mensagem_id = %mensagem.id,
        correlation_id = %mensagem.correlation_id,
        sku = %mensagem.payload.sku,
        "importacao processada"
    );
    Ok(true)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .with_ansi(false)
        .init();

    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@localhost:55432/catalogo".to_owned());
    let pool = PgPool::connect(&url).await?;

    sqlx::query("DELETE FROM mensagens_processadas WHERE mensagem_id = 'importacao-100'")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM produtos WHERE sku = 'SKU-020'")
        .execute(&pool)
        .await?;

    let mensagem = Mensagem {
        id: "importacao-100".to_owned(),
        correlation_id: "req-2026-100".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-020".to_owned(),
            nome: "Tênis".to_owned(),
            preco_centavos: 12990,
        },
    };

    // Simula a mesma mensagem entregue duas vezes pelo broker.
    for entrega in ["primeira", "segunda"] {
        let processada = processar_importacao(&pool, &mensagem).await?;
        println!("{entrega} entrega: processada={processada}");
    }

    let produto = sqlx::query_as::<_, (String, String, i64)>(
        "SELECT sku, nome, preco_centavos FROM produtos WHERE sku = $1",
    )
    .bind("SKU-020")
    .fetch_one(&pool)
    .await?;
    let inbox: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mensagens_processadas WHERE mensagem_id = $1")
            .bind("importacao-100")
            .fetch_one(&pool)
            .await?;

    println!(
        "produto: {} | {} | {} centavos",
        produto.0, produto.1, produto.2
    );
    println!("inbox: {inbox} registro");
    Ok(())
}
