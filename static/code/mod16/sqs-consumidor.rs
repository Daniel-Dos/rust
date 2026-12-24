use std::time::Duration;

use aws_config::BehaviorVersion;
use aws_credential_types::Credentials;
use aws_sdk_sqs::{
    Client,
    types::{Message, MessageSystemAttributeName, QueueAttributeName},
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

async fn url_da_fila(sqs: &Client, nome: &str) -> anyhow::Result<String> {
    let saida = sqs.get_queue_url().queue_name(nome).send().await?;
    Ok(saida.queue_url.expect("queue url"))
}

fn corpo(id: &str, preco_centavos: i64) -> String {
    let mensagem = Mensagem {
        id: id.to_owned(),
        correlation_id: "req-2026-002".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-011".to_owned(),
            nome: "Meia".to_owned(),
            preco_centavos,
        },
    };
    serde_json::to_string(&mensagem).expect("serializar mensagem")
}

fn id_da_mensagem(msg: &Message) -> String {
    msg.body()
        .and_then(|b| serde_json::from_str::<Mensagem<ComandoImportacao>>(b).ok())
        .map(|m| m.id)
        .unwrap_or_else(|| "desconhecida".to_owned())
}

async fn receber(sqs: &Client, url: &str) -> anyhow::Result<Vec<Message>> {
    let saida = sqs
        .receive_message()
        .queue_url(url)
        .max_number_of_messages(1)
        .wait_time_seconds(1) // long polling curto para o exemplo
        .message_system_attribute_names(
            MessageSystemAttributeName::ApproximateReceiveCount,
        )
        .send()
        .await?;
    Ok(saida.messages.unwrap_or_default())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "catalogo-importacoes-consumo";
    let dlq = "catalogo-importacoes-consumo-dlq";

    for nome in [fila, dlq] {
        if let Ok(saida) = sqs.get_queue_url().queue_name(nome).send().await {
            if let Some(url) = saida.queue_url {
                let _ = sqs.delete_queue().queue_url(url).send().await;
            }
        }
    }

    sqs.create_queue().queue_name(dlq).send().await?;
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

    let redrive =
        format!(r#"{{"deadLetterTargetArn":"{arn_dlq}","maxReceiveCount":"2"}}"#);
    sqs.create_queue()
        .queue_name(fila)
        // Visibility 0 só para o exemplo não esperar; em produção use um
        // valor maior que o tempo de processamento.
        .attributes(QueueAttributeName::VisibilityTimeout, "0")
        .attributes(QueueAttributeName::RedrivePolicy, redrive)
        .send()
        .await?;
    let url = url_da_fila(&sqs, fila).await?;

    // 1. Mensagem válida: processa e apaga (ack).
    sqs.send_message()
        .queue_url(&url)
        .message_body(corpo("importacao-002", 4990))
        .send()
        .await?;
    if let Some(msg) = receber(&sqs, &url).await?.into_iter().next() {
        println!(
            "recebida: {} | valida -> delete_message",
            id_da_mensagem(&msg)
        );
        sqs.delete_message()
            .queue_url(&url)
            .receipt_handle(msg.receipt_handle().unwrap_or_default())
            .send()
            .await?;
    }

    // 2. Mensagem inválida: não apaga e devolve a visibilidade (nack).
    sqs.send_message()
        .queue_url(&url)
        .message_body(corpo("importacao-003", 0))
        .send()
        .await?;
    let mut tentativas = 0;
    loop {
        let recebida = receber(&sqs, &url).await?;
        let Some(msg) = recebida.first() else {
            if tentativas >= 2 {
                break;
            }
            continue;
        };
        tentativas += 1;
        let contagem = msg
            .attributes()
            .and_then(|a| a.get(&MessageSystemAttributeName::ApproximateReceiveCount))
            .cloned()
            .unwrap_or_else(|| "?".to_owned());
        println!(
            "recebida: {} | tentativa {} | preco invalido -> change_message_visibility(0)",
            id_da_mensagem(msg),
            contagem
        );
        sqs.change_message_visibility()
            .queue_url(&url)
            .receipt_handle(msg.receipt_handle().unwrap_or_default())
            .visibility_timeout(0)
            .send()
            .await?;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // 3. Depois de maxReceiveCount=2, a mensagem aparece na DLQ.
    let morta = loop {
        if let Some(msg) = receber(&sqs, &url_dlq).await?.into_iter().next() {
            break msg;
        }
    };
    println!("DLQ: {} | preco invalido", id_da_mensagem(&morta));
    sqs.delete_message()
        .queue_url(&url_dlq)
        .receipt_handle(morta.receipt_handle().unwrap_or_default())
        .send()
        .await?;

    Ok(())
}
