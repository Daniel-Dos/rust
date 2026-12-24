use std::str::FromStr;

use anyhow::{Context, Result};
use serde::Deserialize;
use sqlx::{PgPool, postgres::PgPoolOptions};

const MAX_NOME: usize = 80;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProdutoNovoDto {
    sku: String,
    nome: String,
    preco_centavos: i64,
    estoque: i32,
}

#[derive(Debug, Clone, Copy)]
enum Ordenacao {
    Nome,
    Preco,
}

impl Ordenacao {
    fn sql(self) -> &'static str {
        match self {
            Ordenacao::Nome => "nome ASC",
            Ordenacao::Preco => "preco_centavos ASC",
        }
    }
}

impl FromStr for Ordenacao {
    type Err = String;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor {
            "nome" => Ok(Self::Nome),
            "preco" => Ok(Self::Preco),
            outro => Err(format!("valor fora da whitelist: {outro}")),
        }
    }
}

fn validar(dto: &ProdutoNovoDto) -> std::result::Result<(), Vec<String>> {
    let mut erros = Vec::new();
    if dto.sku.trim().is_empty() || dto.sku.len() > 32 {
        erros.push("sku invalido".to_owned());
    }
    if dto.nome.trim().is_empty() || dto.nome.chars().count() > MAX_NOME {
        erros.push(format!("nome deve ter entre 1 e {MAX_NOME} caracteres"));
    }
    if dto.preco_centavos <= 0 {
        erros.push("preco deve ser maior que zero".to_owned());
    }
    if dto.estoque < 0 {
        erros.push("estoque nao pode ser negativo".to_owned());
    }
    if erros.is_empty() { Ok(()) } else { Err(erros) }
}

async fn preparar_banco(pool: &PgPool) -> Result<()> {
    sqlx::raw_sql(
        "CREATE SCHEMA IF NOT EXISTS lab_seg;
         CREATE TABLE IF NOT EXISTS lab_seg.produtos (
             sku TEXT PRIMARY KEY,
             nome TEXT NOT NULL,
             preco_centavos BIGINT NOT NULL CHECK (preco_centavos > 0),
             estoque INTEGER NOT NULL DEFAULT 0 CHECK (estoque >= 0)
         );
         DELETE FROM lab_seg.produtos WHERE sku IN ('SKU-100', 'SKU-101');",
    )
    .execute(pool)
    .await
    .context("criar schema e tabela")?;

    sqlx::raw_sql(
        "DO $$
         BEGIN
             IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'lab_app') THEN
                 CREATE ROLE lab_app LOGIN PASSWORD 'lab_app';
             END IF;
         END
         $$;",
    )
    .execute(pool)
    .await
    .context("criar role da aplicacao")?;

    sqlx::raw_sql(
        "GRANT CONNECT ON DATABASE catalogo TO lab_app;
         GRANT USAGE ON SCHEMA lab_seg TO lab_app;
         GRANT SELECT, INSERT, UPDATE, DELETE ON lab_seg.produtos TO lab_app;",
    )
    .execute(pool)
    .await
    .context("conceder privilegios minimos")?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned());
    let app_url = std::env::var("LAB_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://lab_app:lab_app@localhost:5432/catalogo".to_owned());
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    preparar_banco(&pool).await?;

    let dto: ProdutoNovoDto = serde_json::from_str(
        r#"{"sku":"SKU-100","nome":"Teclado","precoCentavos":12990,"estoque":12}"#,
    )?;
    validar(&dto).expect("produto valido");
    println!(
        "produto valido: {} | {} | {} centavos",
        dto.sku, dto.nome, dto.preco_centavos
    );

    let invalido = ProdutoNovoDto {
        sku: "SKU-101".to_owned(),
        nome: "x".repeat(81),
        preco_centavos: 0,
        estoque: -1,
    };
    let erros = validar(&invalido).expect_err("produto invalido");
    println!("erros de entrada: {}", erros.len());
    for erro in erros {
        println!("- {erro}");
    }

    let ordem = "preco; DROP TABLE produtos".parse::<Ordenacao>();
    println!(
        "ordenacao rejeitada: {}",
        ordem.expect_err("texto fora da whitelist")
    );
    println!("sql de ordenacao permitido: ORDER BY {}", Ordenacao::Preco.sql());

    let app = PgPoolOptions::new().max_connections(1).connect(&app_url).await?;
    let inseridos = sqlx::query(
        "INSERT INTO lab_seg.produtos (sku, nome, preco_centavos, estoque)
         VALUES ($1, $2, $3, $4)",
    )
    .bind("SKU-100")
    .bind("Teclado")
    .bind(12990_i64)
    .bind(12_i32)
    .execute(&app)
    .await
    .context("DML como lab_app")?;
    println!("role lab_app: DML permitido={}", inseridos.rows_affected() == 1);

    let ddl = sqlx::query("CREATE TABLE lab_seg.teste_negado (id int)")
        .execute(&app)
        .await;
    let bloqueado = ddl
        .as_ref()
        .err()
        .and_then(|erro| erro.as_database_error())
        .and_then(|erro| erro.code())
        .is_some_and(|codigo| codigo == "42501");
    println!("role lab_app: DDL bloqueado={bloqueado}");

    if ddl.is_ok() {
        let _ = sqlx::query("DROP TABLE lab_seg.teste_negado")
            .execute(&pool)
            .await;
    }
    Ok(())
}
