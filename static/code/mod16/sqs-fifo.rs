use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{QueueAttributeName, SendMessageBatchRequestEntry},
};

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

fn entrada(id: &str, corpo: &str, dedup: &str) -> anyhow::Result<SendMessageBatchRequestEntry> {
    Ok(SendMessageBatchRequestEntry::builder()
        .id(id)
        .message_body(corpo)
        .message_group_id("SKU-010")
        .message_deduplication_id(dedup)
        .build()?)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "catalogo-importacoes.fifo";

    if let Ok(saida) = sqs.get_queue_url().queue_name(fila).send().await {
        if let Some(url) = saida.queue_url {
            let _ = sqs.delete_queue().queue_url(url).send().await;
        }
    }

    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::FifoQueue, "true")
        .attributes(QueueAttributeName::ContentBasedDeduplication, "false")
        .send()
        .await?;
    let url = sqs
        .get_queue_url()
        .queue_name(fila)
        .send()
        .await?
        .queue_url
        .expect("queue url");

    // Até 10 entradas por lote; o mesmo MessageGroupId preserva a ordem.
    let resposta = sqs
        .send_message_batch()
        .queue_url(&url)
        .entries(entrada("1", "SKU-010: primeiro", "importacao-001")?)
        .entries(entrada("2", "SKU-010: segundo", "importacao-002")?)
        .send()
        .await?;
    println!(
        "fifo: {fila} | enviadas={} | falhas={}",
        resposta.successful().len(),
        resposta.failed().len()
    );

    let recebida = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(10)
        .send()
        .await?
        .messages
        .unwrap_or_default();
    for msg in &recebida {
        println!("recebida: {}", msg.body().unwrap_or("<sem corpo>"));
    }
    for msg in &recebida {
        sqs.delete_message()
            .queue_url(&url)
            .receipt_handle(msg.receipt_handle().unwrap_or_default())
            .send()
            .await?;
    }
    Ok(())
}
