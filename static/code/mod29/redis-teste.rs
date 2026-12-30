use redis::AsyncCommands;

fn chave(prefixo: &str, sku: &str) -> String {
    format!("{prefixo}:produto:{sku}")
}

#[tokio::test]
async fn cache_hit_miss_e_invalidacao() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let client = redis::Client::open(url)?;
    let mut con = client.get_connection_manager().await?;

    // Prefixo unico por processo evita colidir com outras execucoes e com
    // chaves reais; no fim o teste remove apenas o que criou.
    let prefixo = format!("teste:{}", std::process::id());
    let chave = chave(&prefixo, "SKU-900");

    let _: () = con.del(&chave).await?;
    let _: () = con.set_ex(&chave, "preco=12990", 30).await?;

    let lido: Option<String> = con.get(&chave).await?;
    assert_eq!(lido.as_deref(), Some("preco=12990"));

    let removidas: usize = con.del(&chave).await?;
    assert_eq!(removidas, 1);

    let depois: Option<String> = con.get(&chave).await?;
    assert!(depois.is_none());
    Ok(())
}

#[tokio::test]
async fn redis_fora_vira_erro_tratado() {
    let client = redis::Client::open("redis://127.0.0.1:1/").expect("url valida");
    let resultado = tokio::time::timeout(
        std::time::Duration::from_millis(200),
        client.get_multiplexed_async_connection(),
    )
    .await;
    assert!(!matches!(resultado, Ok(Ok(_))));
}
