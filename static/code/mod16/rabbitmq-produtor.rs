use lapin::{
    BasicProperties, Connection, ConnectionProperties, options::*, types::FieldTable,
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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let addr = std::env::var("AMQP_ADDR")
        .unwrap_or_else(|_| "amqp://catalogo:catalogo@localhost:5672/%2f".to_owned());
    let conn = Connection::connect(&addr, ConnectionProperties::default()).await?;
    let channel = conn.create_channel().await?;

    channel
        .exchange_declare(
            "catalogo.importacoes".into(),
            lapin::ExchangeKind::Direct,
            ExchangeDeclareOptions { durable: true, ..Default::default() },
            FieldTable::default(),
        )
        .await?;
    channel
        .exchange_declare(
            "catalogo.dlx".into(),
            lapin::ExchangeKind::Direct,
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

    channel
        .confirm_select(ConfirmSelectOptions::default())
        .await?;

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
    let corpo = serde_json::to_vec(&mensagem)?;
    let props = BasicProperties::default()
        .with_content_type("application/json".into())
        .with_delivery_mode(2)
        .with_message_id(mensagem.id.clone().into())
        .with_correlation_id(mensagem.correlation_id.clone().into());

    let confirm = channel
        .basic_publish(
            "catalogo.importacoes".into(),
            "importacao".into(),
            BasicPublishOptions::default(),
            &corpo,
            props,
        )
        .await?
        .await?;

    println!("topologia declarada: catalogo.importacoes (DLQ catalogo.importacoes.dlq)");
    println!(
        "publicada: {} | correlation={} | confirmada={}",
        mensagem.id,
        mensagem.correlation_id,
        confirm.is_ack()
    );

    channel
        .close(200, "OK".into())
        .await?;
    conn.close(200, "OK".into()).await?;
    Ok(())
}
