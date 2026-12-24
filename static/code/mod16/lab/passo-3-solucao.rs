use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{MessageAttributeValue, QueueAttributeName},
};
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

async fn cliente() -> Client {
    let endpoint = std::env::var("AWS_ENDPOINT_URL")
        .unwrap_or_else(|_| "http://localhost:4566".to_owned());
    let config = aws_config::defaults(BehaviorVersion::latest())
        .endpoint_url(endpoint)
        .region(aws_config::Region::new("us-east-1"))
        .credentials_provider(Credentials::new("test", "test", None, None, "floci"))
        .load()
        .await;
    Client::new(&config)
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

async fn processar(pool: &PgPool, mensagem: &Mensagem<ComandoImportacao>) -> anyhow::Result<bool> {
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
    Ok(true)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "lab3-importacoes";
    if let Ok(saida) = sqs.get_queue_url().queue_name(fila).send().await {
        if let Some(url) = saida.queue_url {
            let _ = sqs.delete_queue().queue_url(url).send().await;
        }
    }
    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::VisibilityTimeout, "0")
        .send()
        .await?;
    let url = sqs
        .get_queue_url()
        .queue_name(fila)
        .send()
        .await?
        .queue_url
        .expect("URL da fila");

    let url_banco = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@localhost:55432/catalogo".to_owned());
    let pool = PgPool::connect(&url_banco).await?;
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS mensagens_processadas (
            mensagem_id TEXT PRIMARY KEY,
            processada_em TIMESTAMPTZ NOT NULL DEFAULT now()
        )
        "#,
    )
    .execute(&pool)
    .await?;
    sqlx::query("DELETE FROM mensagens_processadas WHERE mensagem_id = 'lab-100'")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM produtos WHERE sku = 'SKU-040'")
        .execute(&pool)
        .await?;

    let mensagem = Mensagem {
        id: "lab-100".to_owned(),
        correlation_id: "req-lab-100".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-040".to_owned(),
            nome: "Monitor".to_owned(),
            preco_centavos: 79990,
        },
    };
    sqs.send_message()
        .queue_url(&url)
        .message_body(serde_json::to_string(&mensagem)?)
        .message_attributes(
            "correlation_id",
            MessageAttributeValue::builder()
                .data_type("String")
                .string_value(&mensagem.correlation_id)
                .build()?,
        )
        .send()
        .await?;

    let primeira = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .wait_time_seconds(2)
        .message_attribute_names("All")
        .send()
        .await?
        .messages
        .and_then(|m| m.into_iter().next())
        .expect("mensagem na fila");
    let correlation = primeira
        .message_attributes()
        .and_then(|m| m.get("correlation_id"))
        .and_then(|v| v.string_value())
        .unwrap_or("ausente");
    println!("mensagem recebida: {} | correlation={}", mensagem.id, correlation);

    let lida1: Mensagem<ComandoImportacao> =
        serde_json::from_str(primeira.body().unwrap_or_default())?;
    let processada1 = processar(&pool, &lida1).await?;
    println!("entrega 1: processada={processada1}");

    // Não apaga: simula falha após o efeito. A mensagem volta a ficar visível.
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let segunda = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .wait_time_seconds(2)
        .send()
        .await?
        .messages
        .and_then(|m| m.into_iter().next())
        .expect("mensagem reentregue");
    let lida2: Mensagem<ComandoImportacao> =
        serde_json::from_str(segunda.body().unwrap_or_default())?;
    let processada2 = processar(&pool, &lida2).await?;
    println!("reentrega: processada={processada2} (duplicada)");
    sqs.delete_message()
        .queue_url(&url)
        .receipt_handle(segunda.receipt_handle().unwrap_or_default())
        .send()
        .await?;

    let produto: (String, String, i64) = sqlx::query_as(
        "SELECT sku, nome, preco_centavos FROM produtos WHERE sku = $1",
    )
    .bind("SKU-040")
    .fetch_one(&pool)
    .await?;
    let inbox: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mensagens_processadas WHERE mensagem_id = $1")
            .bind("lab-100")
            .fetch_one(&pool)
            .await?;
    println!(
        "produto: {} | {} | {} centavos",
        produto.0, produto.1, produto.2
    );
    println!("inbox: {inbox} registro");
    Ok(())
}
