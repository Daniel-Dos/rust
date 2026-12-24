use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result};
use secrecy::SecretBox;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Buffer {
    fn conteudo(&self) -> String {
        String::from_utf8(self.0.lock().expect("buffer").clone()).expect("utf8")
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("buffer").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Buffer {
    type Writer = Buffer;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Credencial {
    usuario: String,
    senha: SecretBox<String>,
    token: SecretBox<String>,
}

/// `pool`, `senha` e `token` ficam fora do span; usuario e sku são campos seguros.
#[tracing::instrument(skip(pool, senha, token, preco_centavos))]
async fn criar_produto(
    pool: &PgPool,
    usuario: &str,
    senha: &str,
    token: &str,
    sku: &str,
    preco_centavos: i64,
) -> Result<&'static str> {
    if senha.is_empty() || token.is_empty() {
        anyhow::bail!("credencial ausente");
    }

    if preco_centavos <= 0 {
        sqlx::query(
            "INSERT INTO lab_seg.auditoria (ator, acao, recurso, resultado)
             VALUES ($1, 'produto.rejeitado', $2, 'rejeitado')",
        )
        .bind(usuario)
        .bind(sku)
        .execute(pool)
        .await
        .context("gravar auditoria de rejeicao")?;
        tracing::warn!(motivo = "preco invalido", "produto rejeitado");
        return Ok("rejeitado");
    }

    sqlx::query(
        "INSERT INTO lab_seg.auditoria (ator, acao, recurso, resultado)
         VALUES ($1, 'produto.criado', $2, 'sucesso')",
    )
    .bind(usuario)
    .bind(sku)
    .execute(pool)
    .await
    .context("gravar auditoria de sucesso")?;
    tracing::info!("produto criado");
    Ok("sucesso")
}

#[tokio::main]
async fn main() -> Result<()> {
    let credencial = Credencial {
        usuario: "maria".to_owned(),
        senha: SecretBox::new(Box::new("senha-de-maria".to_owned())),
        token: SecretBox::new(Box::new("tok-secreto-200".to_owned())),
    };
    let debug = format!("{credencial:?}");
    println!(
        "debug redigido: {}",
        !debug.contains("senha-de-maria") && !debug.contains("tok-secreto-200")
    );

    let buffer = Buffer::default();
    let assinante = tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_writer(buffer.clone())
        .finish();
    tracing::subscriber::set_global_default(assinante).expect("subscriber global");

    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned());
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    let schema_existe: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.schemata WHERE schema_name = 'lab_seg')",
    )
    .fetch_one(&pool)
    .await?;
    if !schema_existe {
        sqlx::raw_sql("CREATE SCHEMA lab_seg")
            .execute(&pool)
            .await
            .context("criar schema")?;
    }

    let tabela_existe: bool = sqlx::query_scalar(
        "SELECT to_regclass('lab_seg.auditoria') IS NOT NULL",
    )
    .fetch_one(&pool)
    .await?;
    if !tabela_existe {
        sqlx::raw_sql(
            "CREATE TABLE lab_seg.auditoria (
                 id BIGSERIAL PRIMARY KEY,
                 ator TEXT NOT NULL,
                 acao TEXT NOT NULL,
                 recurso TEXT NOT NULL,
                 resultado TEXT NOT NULL,
                 criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
             )",
        )
        .execute(&pool)
        .await
        .context("criar tabela de auditoria")?;
    }

    sqlx::query("DELETE FROM lab_seg.auditoria WHERE recurso IN ('SKU-200', 'SKU-201')")
        .execute(&pool)
        .await
        .context("limpar auditoria de teste")?;

    let sucesso = criar_produto(
        &pool,
        "maria",
        "senha-de-maria",
        "tok-secreto-200",
        "SKU-200",
        15990,
    )
    .await?;
    let rejeitado = criar_produto(
        &pool,
        "maria",
        "senha-de-maria",
        "tok-secreto-200",
        "SKU-201",
        0,
    )
    .await?;
    println!("registro sucesso: {sucesso}");
    println!("registro rejeitado: {rejeitado}");

    let saida = buffer.conteudo();
    println!("{}", saida.trim());
    println!(
        "log contem senha: {}",
        saida.contains("senha-de-maria")
    );
    println!(
        "log contem token: {}",
        saida.contains("tok-secreto-200")
    );

    let eventos: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT ator, acao, recurso, resultado
         FROM lab_seg.auditoria
         WHERE recurso IN ('SKU-200', 'SKU-201')
         ORDER BY id",
    )
    .fetch_all(&pool)
    .await?;
    println!("auditoria: {} eventos", eventos.len());
    for (ator, acao, recurso, resultado) in eventos {
        println!("- {ator} | {acao} | {recurso} | {resultado}");
    }
    Ok(())
}
