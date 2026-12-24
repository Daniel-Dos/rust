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

fn corpo(id: &str, preco_centavos: i64) -> String {
    serde_json::to_string(&Mensagem {
        id: id.to_owned(),
        correlation_id: "req-lab-002".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-031".to_owned(),
            nome: "Teclado".to_owned(),
            preco_centavos,
        },
    })
    .expect("serializar mensagem")
}

fn id_da_mensagem(msg: &Message) -> String {
    msg.body()
        .and_then(|b| serde_json::from_str::<Mensagem<ComandoImportacao>>(b).ok())
        .map(|m| m.id)
        .unwrap_or_else(|| "desconhecida".to_owned())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let sqs = cliente().await;
    let fila = "lab2-importacoes";
    let fila_morta = "lab2-importacoes-dlq";

    for nome in [fila, fila_morta] {
        if let Ok(saida) = sqs.get_queue_url().queue_name(nome).send().await {
            if let Some(url) = saida.queue_url {
                let _ = sqs.delete_queue().queue_url(url).send().await;
            }
        }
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
        r#"{{"deadLetterTargetArn":"{arn_dlq}","maxReceiveCount":"2"}}"#
    );
    sqs.create_queue()
        .queue_name(fila)
        .attributes(QueueAttributeName::VisibilityTimeout, "0")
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

    // Mensagem válida: processa e apaga (ack).
    sqs.send_message()
        .queue_url(&url)
        .message_body(corpo("lab-201", 19990))
        .send()
        .await?;
    let recebidas = sqs
        .receive_message()
        .queue_url(&url)
        .max_number_of_messages(1)
        .send()
        .await?
        .messages
        .unwrap_or_default();
    if let Some(msg) = recebidas.first() {
        println!("recebida: {} | valida -> ack (delete_message)", id_da_mensagem(msg));
        sqs.delete_message()
            .queue_url(&url)
            .receipt_handle(msg.receipt_handle().unwrap_or_default())
            .send()
            .await?;
    }

    // Mensagem venenosa: não apaga e devolve à visibilidade (nack).
    sqs.send_message()
        .queue_url(&url)
        .message_body(corpo("lab-202", 0))
        .send()
        .await?;
    let mut tentativas = 0;
    loop {
        let recebidas = sqs
            .receive_message()
            .queue_url(&url)
            .max_number_of_messages(1)
            .message_system_attribute_names(MessageSystemAttributeName::ApproximateReceiveCount)
            .send()
            .await?
            .messages
            .unwrap_or_default();
        let Some(msg) = recebidas.first() else {
            if tentativas >= 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            continue;
        };
        tentativas += 1;
        let tentativa = msg
            .attributes
            .as_ref()
            .and_then(|a| a.get(&MessageSystemAttributeName::ApproximateReceiveCount))
            .cloned()
            .unwrap_or_else(|| "?".to_owned());
        println!(
            "recebida: {} | tentativa {} | nack (change_message_visibility 0)",
            id_da_mensagem(msg),
            tentativa
        );
        sqs.change_message_visibility()
            .queue_url(&url)
            .receipt_handle(msg.receipt_handle().unwrap_or_default())
            .visibility_timeout(0)
            .send()
            .await?;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    // Após maxReceiveCount=2, o redrive move a mensagem para a DLQ.
    let morta = loop {
        let recebidas = sqs
            .receive_message()
            .queue_url(&url_dlq)
            .max_number_of_messages(1)
            .send()
            .await?
            .messages
            .unwrap_or_default();
        if let Some(msg) = recebidas.into_iter().next() {
            break msg;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    };
    println!(
        "redrive: {} | DLQ apos maxReceiveCount=2",
        id_da_mensagem(&morta)
    );
    sqs.delete_message()
        .queue_url(&url_dlq)
        .receipt_handle(morta.receipt_handle().unwrap_or_default())
        .send()
        .await?;
    Ok(())
}
