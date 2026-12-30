use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let client = redis::Client::open(url)?;
    let mut con = client.get_connection_manager().await?;

    // Pipeline: varias chaves em uma ida e volta. Ainda nao e atomico.
    let (a, b, c): (Option<String>, Option<String>, Option<String>) = redis::pipe()
        .cmd("GET")
        .arg("lab9:produto:SKU-001")
        .cmd("GET")
        .arg("lab9:produto:SKU-002")
        .cmd("GET")
        .arg("lab9:produto:SKU-003")
        .query_async(&mut con)
        .await?;
    println!(
        "pipeline: a={} b={} c={}",
        a.as_deref().unwrap_or("nil"),
        b.as_deref().unwrap_or("nil"),
        c.as_deref().unwrap_or("nil")
    );

    // Lua executa no servidor, sem ida e volta entre leitura e escrita.
    // Aqui o script sobe o contador e so grava o resultado se estourar o limite.
    let script = redis::Script::new(
        r#"
        local atual = tonumber(redis.call('GET', KEYS[1]) or '0')
        if atual >= tonumber(ARGV[1]) then
            return 0
        end
        redis.call('INCR', KEYS[1])
        return 1
        "#,
    );
    let _: () = con.del("lab9:tentativas:login").await?;
    let mut permitidas = 0;
    for _ in 0..3 {
        let ok: i64 = script
            .key("lab9:tentativas:login")
            .arg(2)
            .invoke_async(&mut con)
            .await?;
        permitidas += ok;
    }
    let total: i64 = con.get("lab9:tentativas:login").await?;
    println!("lua: permitidas={permitidas} contador={total}");
    println!("limite respeitado: {}", permitidas == 2 && total == 2);
    Ok(())
}
