use futures_lite::StreamExt;
use lapin::{
    BasicProperties, Connection, ConnectionProperties, ExchangeKind, options::*,
    types::FieldTable,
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

async fn declarar_topologia(channel: &lapin::Channel) -> anyhow::Result<()> {
    channel
        .exchange_declare(
            "catalogo.importacoes".into(),
            ExchangeKind::Direct,
            ExchangeDeclareOptions { durable: true, ..Default::default() },
            FieldTable::default(),
        )
        .await?;
    channel
        .exchange_declare(
            "catalogo.dlx".into(),
            ExchangeKind::Direct,
            ExchangeDeclareOptions { durable: true, ..Default::default() },
            FieldTable::default(),
        )
        .await?;

    let mut args = FieldTable::default();
    args.insert(
        "x-dead-letter-exchange".into(),
        lapin::types::AMQPValue::LongString("catalogo.dlx".into()),
    );
    args.insert(
        "x-dead-letter-routing-key".into(),
        lapin::types::AMQPValue::LongString("importacao.falha".into()),
    );
    channel
        .queue_declare(
            "catalogo.importacoes".into(),
            QueueDeclareOptions::durable(),
            args,
        )
        .await?;
    channel
        .queue_declare(
            "catalogo.importacoes.dlq".into(),
            QueueDeclareOptions::durable(),
            FieldTable::default(),
        )
        .await?;
    channel
        .queue_bind(
            "catalogo.importacoes".into(),
            "catalogo.importacoes".into(),
            "importacao".into(),
            QueueBindOptions::default(),
            FieldTable::default(),
        )
        .await?;
    channel
        .queue_bind(
            "catalogo.importacoes.dlq".into(),
            "catalogo.dlx".into(),
            "importacao.falha".into(),
            QueueBindOptions::default(),
            FieldTable::default(),
        )
        .await?;
    Ok(())
}

fn mensagem(id: &str, preco_centavos: i64) -> Vec<u8> {
    serde_json::to_vec(&Mensagem {
        id: id.to_owned(),
        correlation_id: "req-2026-002".to_owned(),
        payload: ComandoImportacao {
            sku: "SKU-011".to_owned(),
            nome: "Meia".to_owned(),
            preco_centavos,
        },
    })
    .expect("serializar mensagem")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let addr = std::env::var("AMQP_ADDR")
        .unwrap_or_else(|_| "amqp://catalogo:catalogo@localhost:5672/%2f".to_owned());
    let conn = Connection::connect(&addr, ConnectionProperties::default()).await?;
    let channel = conn.create_channel().await?;
    declarar_topologia(&channel).await?;

    channel
        .queue_purge("catalogo.importacoes".into(), QueuePurgeOptions::default())
        .await?;
    channel
        .queue_purge("catalogo.importacoes.dlq".into(), QueuePurgeOptions::default())
        .await?;
    channel
        .confirm_select(ConfirmSelectOptions::default())
        .await?;

    for (id, preco) in [("importacao-002", 4990), ("importacao-003", 0)] {
        let corpo = mensagem(id, preco);
        channel
            .basic_publish(
                "catalogo.importacoes".into(),
                "importacao".into(),
                BasicPublishOptions::default(),
                &corpo,
                BasicProperties::default()
                    .with_content_type("application/json".into())
                    .with_delivery_mode(2),
            )
            .await?
            .await?;
    }

    // Limita a 1 mensagem não confirmada por vez neste consumidor.
    channel
        .basic_qos(1, BasicQosOptions { global: false })
        .await?;
    let mut consumer = channel
        .basic_consume(
            "catalogo.importacoes".into(),
            "worker-importacoes".into(),
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    for _ in 0..2 {
        let delivery = consumer
            .next()
            .await
            .ok_or_else(|| anyhow::anyhow!("consumer cancelado"))??;
        let mensagem: Mensagem<ComandoImportacao> = serde_json::from_slice(&delivery.data)?;
        if mensagem.payload.preco_centavos <= 0 {
            println!(
                "recebida: {} | preco invalido -> nack (requeue=false)",
                mensagem.id
            );
            delivery
                .nack(BasicNackOptions {
                    multiple: false,
                    requeue: false,
                })
                .await?;
        } else {
            println!("recebida: {} | valida -> ack", mensagem.id);
            delivery.ack(BasicAckOptions::default()).await?;
        }
    }

    let morta = loop {
        match channel
            .basic_get("catalogo.importacoes.dlq".into(), BasicGetOptions::default())
            .await?
        {
            Some(msg) => break msg,
            None => tokio::time::sleep(std::time::Duration::from_millis(50)).await,
        }
    };
    let mensagem: Mensagem<ComandoImportacao> = serde_json::from_slice(&morta.delivery.data)?;
    println!("DLQ: {} | preco invalido", mensagem.id);
    morta.delivery.ack(BasicAckOptions::default()).await?;

    channel.close(200, "OK".into()).await?;
    conn.close(200, "OK".into()).await?;
    Ok(())
}
