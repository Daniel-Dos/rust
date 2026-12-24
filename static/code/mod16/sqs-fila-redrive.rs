use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{MessageAttributeValue, QueueAttributeName},
};
use serde::Serialize;

#[derive(Serialize)]
struct Mensagem<T> {
    id: String,
    correlation_id: String,
    tipo: String,
    payload: T,
}

#[derive(Serialize)]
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

async fn url_da_fila(sqs: &Client, nome: &str) -> anyhow::Result<String> {
    let saida = sqs.get_queue_url().queue_name(nome).send().await?;
    Ok(saida.queue_url.expect("queue url"))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "catalogo-importacoes";
    let dlq = "catalogo-importacoes-dlq";

    // Recria as filas para o cenário ser repetível.
    for nome in [fila, dlq] {
        if let Ok(saida) = sqs.get_queue_url().queue_name(nome).send().await {
            if let Some(url) = saida.queue_url {
                let _ = sqs.delete_queue().queue_url(url).send().await;
            }
        }
    }

    // 1. A DLQ nasce primeiro porque a Redrive Policy aponta para o ARN dela.
    sqs.create_queue()
        .queue_name(dlq)
        .attributes(QueueAttributeName::MessageRetentionPeriod, "1209600")
        .send()
        .await?;
    let url_dlq = url_da_fila(&sqs, dlq).await?;
    let arn_dlq = sqs
        .get_queue_attributes()
        .queue_url(&url_dlq)
        .attribute_names(QueueAttributeName::QueueArn)
        .send()
        .await?
        .attributes
        .and_then(|mut a| a.remove(&QueueAttributeName::QueueArn))
        .expect("ARN da DLQ");

    // 2. A fila principal referencia a DLQ e define maxReceiveCount.
    let redrive =
        format!(r#"{{"deadLetterTargetArn":"{arn_dlq}","maxReceiveCount":"3"}}"#);
    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::VisibilityTimeout, "30")
        .attributes(QueueAttributeName::RedrivePolicy, redrive)
        .send()
        .await?;
    let url = url_da_fila(&sqs, fila).await?;

    // 3. Publica o corpo JSON e os metadados que o consumidor usa.
    let mensagem = Mensagem {
        id: "importacao-001".to_owned(),
        correlation_id: "req-2026-001".to_owned(),
        tipo: "importacao.criada".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-010".to_owned(),
            nome: "Boné".to_owned(),
            preco_centavos: 3590,
        },
    };
    let corpo = serde_json::to_string(&mensagem)?;
    let resposta = sqs
        .send_message()
        .queue_url(&url)
        .message_body(corpo)
        .message_attributes(
            "correlation_id",
            MessageAttributeValue::builder()
                .data_type("String")
                .string_value(&mensagem.correlation_id)
                .build()?,
        )
        .message_attributes(
            "tipo",
            MessageAttributeValue::builder()
                .data_type("String")
                .string_value(&mensagem.tipo)
                .build()?,
        )
        .send()
        .await?;

    println!("fila: {fila} (DLQ {dlq}, maxReceiveCount=3)");
    println!(
        "publicada: {} | message_id gerado={} | atributos=correlation_id,tipo",
        mensagem.id,
        resposta.message_id().is_some()
    );
    Ok(())
}
