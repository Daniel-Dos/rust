use std::{str::FromStr, time::Duration};

use sqlx::{
    FromRow,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

#[derive(Debug, FromRow)]
struct ItemRow {
    id: i64,
    nome: String,
    #[sqlx(rename = "preco_centavos")]
    preco: i64,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://catalogo.db".to_owned());

    let options = SqliteConnectOptions::from_str(&url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(options)
        .await?;

    // O schema já foi aplicado por `sqlx migrate run` antes de subir a API.
    let itens = sqlx::query_as::<_, ItemRow>(
        "SELECT id, nome, preco_centavos FROM itens ORDER BY id",
    )
    .fetch_all(&pool)
    .await?;

    println!("{} itens no catálogo", itens.len());
    pool.close().await;
    Ok(())
}
