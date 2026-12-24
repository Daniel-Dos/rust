use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{MessageAttributeValue, QueueAttributeName},
};
use serde::{Deserialize, Serialize};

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

async fn apagar_fila(sqs: &Client, nome: &str) {
    if let Ok(saida) = sqs.get_queue_url().queue_name(nome).send().await {
        if let Some(url) = saida.queue_url {
            let _ = sqs.delete_queue().queue_url(url).send().await;
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "lab1-importacoes";
    let fila_morta = "lab1-importacoes-dlq";

    for nome in [fila, fila_morta] {
        apagar_fila(&sqs, nome).await;
    }

    sqs.create_queue().queue_name(fila_morta).send().await?;
    let url_dlq = format!("http://localhost:4566/000000000000/{fila_morta}");
    let arn_dlq = sqs
        .get_queue_attributes()
        .queue_url(&url_dlq)
        .attribute_names(QueueAttributeName::QueueArn)
        .send()
        .await?
        .attributes
        .and_then(|mut a| a.remove(&QueueAttributeName::QueueArn))
        .expect("ARN da DLQ");
    let redrive = format!(
        r#"{{"deadLetterTargetArn":"{arn_dlq}","maxReceiveCount":"3"}}"#
    );
    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::VisibilityTimeout, "10")
        .attributes(QueueAttributeName::RedrivePolicy, redrive)
        .send()
        .await?;
    let url = sqs
        .get_queue_url()
        .queue_name(fila)
        .send()
        .await?
        .queue_url
        .expect("URL da fila");
    println!("fila criada: {fila} (DLQ {fila_morta})");

    let mensagem = Mensagem {
        id: "lab-001".to_owned(),
        correlation_id: "req-lab-001".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-030".to_owned(),
            nome: "Mouse".to_owned(),
            preco_centavos: 8990,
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
    println!("mensagem publicada: {}", mensagem.id);

    let recebidas = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .wait_time_seconds(2)
        .message_attribute_names("All")
        .send()
        .await?
        .messages
        .unwrap_or_default();
    let msg = recebidas.first().expect("mensagem na fila");
    let lida: Mensagem<ComandoImportacao> =
        serde_json::from_str(msg.body().unwrap_or_default())?;
    println!(
        "mensagem recebida: {} | {} | {} | {} centavos",
        lida.id, lida.payload.sku, lida.payload.nome, lida.payload.preco_centavos
    );
    sqs.delete_message()
        .queue_url(&url)
        .receipt_handle(msg.receipt_handle().unwrap_or_default())
        .send()
        .await?;
    println!("ack: delete_message executado");

    let depois = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .send()
        .await?
        .messages
        .unwrap_or_default();
    println!("fila vazia apos ack: {}", depois.is_empty());
    Ok(())
}
