use std::sync::Arc;
use std::time::Duration;

use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{MessageAttributeValue, QueueAttributeName},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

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

async fn processar(pool: &PgPool, mensagem: &Mensagem<ComandoImportacao>) -> anyhow::Result<()> {
    let mut tx: Transaction<'_, Postgres> = pool.begin().await?;
    let inserida = sqlx::query_scalar::<_, String>(
        r#"
        INSERT INTO mensagens_processadas (mensagem_id)
        VALUES ($1)
        ON CONFLICT (mensagem_id) DO NOTHING
        RETURNING mensagem_id
        "#,
    )
    .bind(&mensagem.id)
    .fetch_optional(&mut *tx)
    .await?;
    if inserida.is_some() {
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
    }
    tx.commit().await?;
    Ok(())
}

async fn worker(
    sqs: Client,
    url: String,
    pool: PgPool,
    token: CancellationToken,
    inicio: Arc<Notify>,
) -> anyhow::Result<u32> {
    let mut processadas = 0;
    loop {
        tokio::select! {
            biased;
            _ = token.cancelled() => break,
            recebida = sqs
                .receive_message()
                .queue_url(&url)
                .max_number_of_messages(1)
                .wait_time_seconds(1)
                .send() => {
                let Some(msg) = recebida?.messages.and_then(|m| m.into_iter().next()) else {
                    continue;
                };
                let mensagem: Mensagem<ComandoImportacao> =
                    serde_json::from_str(msg.body().unwrap_or_default())?;
                println!("processando: {}", mensagem.id);
                inicio.notify_one();
                tokio::time::sleep(Duration::from_millis(500)).await;
                processar(&pool, &mensagem).await?;
                sqs.delete_message()
                    .queue_url(&url)
                    .receipt_handle(msg.receipt_handle().unwrap_or_default())
                    .send()
                    .await?;
                println!("ack: {}", mensagem.id);
                processadas += 1;
            }
        }
    }
    Ok(processadas)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "lab4-importacoes";
    if let Ok(saida) = sqs.get_queue_url().queue_name(fila).send().await {
        if let Some(url) = saida.queue_url {
            let _ = sqs.delete_queue().queue_url(url).send().await;
        }
    }
    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::VisibilityTimeout, "30")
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
    sqlx::query("DELETE FROM mensagens_processadas WHERE mensagem_id LIKE 'lab-4%'")
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM produtos WHERE sku IN ('SKU-041', 'SKU-042')")
        .execute(&pool)
        .await?;

    let mensagens = [
        Mensagem {
            id: "lab-401".to_owned(),
            correlation_id: "req-lab-401".to_owned(),
            payload: ComandoImportacao {
                sku: "SKU-041".to_owned(),
                nome: "Headset".to_owned(),
                preco_centavos: 24990,
            },
        },
        Mensagem {
            id: "lab-402".to_owned(),
            correlation_id: "req-lab-402".to_owned(),
            payload: ComandoImportacao {
                sku: "SKU-042".to_owned(),
                nome: "Webcam".to_owned(),
                preco_centavos: 18990,
            },
        },
    ];
    for mensagem in &mensagens {
        sqs.send_message()
            .queue_url(&url)
            .message_body(serde_json::to_string(mensagem)?)
            .message_attributes(
                "correlation_id",
                MessageAttributeValue::builder()
                    .data_type("String")
                    .string_value(&mensagem.correlation_id)
                    .build()?,
            )
            .send()
            .await?;
    }

    let token = CancellationToken::new();
    let inicio = Arc::new(Notify::new());
    let tarefa = tokio::spawn(worker(
        sqs.clone(),
        url.clone(),
        pool.clone(),
        token.clone(),
        inicio.clone(),
    ));

    inicio.notified().await;
    println!("sinal de parada recebido");
    token.cancel();
    let processadas = tarefa.await??;
    println!("worker encerrado: processadas={processadas}");

    let produtos: Vec<(String,)> =
        sqlx::query_as("SELECT sku FROM produtos WHERE sku IN ('SKU-041', 'SKU-042') ORDER BY sku")
            .fetch_all(&pool)
            .await?;
    println!(
        "produtos no banco: {}",
        produtos
            .iter()
            .map(|p| p.0.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );

    let restante = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .wait_time_seconds(2)
        .send()
        .await?
        .messages
        .and_then(|m| m.into_iter().next())
        .expect("mensagem restante na fila");
    let lida: Mensagem<ComandoImportacao> =
        serde_json::from_str(restante.body().unwrap_or_default())?;
    println!("mensagem restante na fila: {}", lida.id);
    sqs.delete_message()
        .queue_url(&url)
        .receipt_handle(restante.receipt_handle().unwrap_or_default())
        .send()
        .await?;
    Ok(())
}
