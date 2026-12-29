use std::{str::FromStr, time::Duration};

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned()
    });

    let connect = PgConnectOptions::from_str(&url)?
        .statement_cache_capacity(100);

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Duration::from_secs(600))
        .test_before_acquire(true)
        .connect_with(connect)
        .await?;

    // Embute as migrations no binário e aplica só as pendentes.
    // No Postgres o migrator usa advisory lock, então réplicas não duplicam.
    sqlx::migrate!("./migrations").run(&pool).await?;

    let aplicadas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await?;

    println!("max_conexoes: {}", pool.options().get_max_connections());
    println!("migracoes aplicadas: {aplicadas}");

    pool.close().await;
    Ok(())
}
