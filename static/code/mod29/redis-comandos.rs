use std::collections::HashMap;

use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let client = redis::Client::open(url)?;
    let mut con = client.get_connection_manager().await?;

    let pong: String = redis::cmd("PING").query_async(&mut con).await?;
    println!("ping: {pong}");

    // SET com expiracao em segundos. O valor e um JSON pronto.
    let chave = "lab9:produto:SKU-001";
    let valor = r#"{"sku":"SKU-001","nome":"Teclado","preco_centavos":12990}"#;
    let _: () = con.set_ex(chave, valor, 120).await?;
    let lido: Option<String> = con.get(chave).await?;
    println!("produto no redis: {}", lido.unwrap_or_default());

    // SET NX so grava se a chave nao existir. Retorna true quando gravou.
    let primeiro: bool = redis::cmd("SET")
        .arg("lab9:lock:importacao")
        .arg("worker-1")
        .arg("NX")
        .arg("PX")
        .arg(5_000)
        .query_async(&mut con)
        .await?;
    let segundo: bool = redis::cmd("SET")
        .arg("lab9:lock:importacao")
        .arg("worker-2")
        .arg("NX")
        .arg("PX")
        .arg(5_000)
        .query_async(&mut con)
        .await?;
    println!("lock adquirido: primeiro={primeiro} segundo={segundo}");

    // INCR e atomico. EXPIRE define a janela do contador.
    let _: () = con.del("lab9:contador").await?;
    let _: i64 = con.incr("lab9:contador", 1i64).await?;
    let n: i64 = con.incr("lab9:contador", 1i64).await?;
    let _: bool = con.expire("lab9:contador", 60).await?;
    println!("contador: {n} (expira em 60s)");

    // Hash para campos de um objeto pequeno.
    let _: () = con
        .hset("lab9:estoque:SKU-001", "atual", "42")
        .await?;
    let _: () = con
        .hset("lab9:estoque:SKU-001", "reservado", "5")
        .await?;
    let campos: HashMap<String, String> = con.hgetall("lab9:estoque:SKU-001").await?;
    println!(
        "hash: atual={} reservado={}",
        campos["atual"], campos["reservado"]
    );

    let removidas: usize = con.del("lab9:lock:importacao").await?;
    println!("lock removido: {removidas}");
    Ok(())
}
