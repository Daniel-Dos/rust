use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct Item {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug)]
enum ErroApi {
    NaoEncontrado,
    Conflito,
    Banco(sqlx::Error),
}

fn mapear_erro(erro: sqlx::Error) -> ErroApi {
    match erro {
        sqlx::Error::RowNotFound => ErroApi::NaoEncontrado,
        sqlx::Error::Database(db) if db.is_unique_violation() => ErroApi::Conflito,
        outro => ErroApi::Banco(outro),
    }
}

async fn criar(pool: &SqlitePool, nome: &str, preco: i64) -> Result<Item, ErroApi> {
    sqlx::query_as::<_, Item>(
        "INSERT INTO itens (nome, preco_centavos) VALUES (?, ?) \
         RETURNING id, nome, preco_centavos",
    )
    .bind(nome)
    .bind(preco)
    .fetch_one(pool)
    .await
    .map_err(mapear_erro)
}

async fn transferir(
    pool: &SqlitePool,
    de: i64,
    para: i64,
    valor: i64,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    sqlx::query("UPDATE contas SET saldo = saldo - ? WHERE id = ?")
        .bind(valor)
        .bind(de)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE contas SET saldo = saldo + ? WHERE id = ?")
        .bind(valor)
        .bind(para)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // As funções acima rodam contra um banco migrado. Aqui só criamos o pool
    // para o exemplo compilar sem exigir um arquivo de banco no build.
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    let _ = (&pool, criar, transferir);
    Ok(())
}
