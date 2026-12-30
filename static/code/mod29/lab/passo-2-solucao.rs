use std::collections::HashMap;

use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

const TTL_SEGUNDOS: u64 = 120;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Produto {
    sku: String,
    preco_centavos: i64,
}

struct Repositorio {
    produtos: HashMap<String, Produto>,
    consultas: usize,
}

impl Repositorio {
    fn novo() -> Self {
        let itens = [
            ("SKU-010", 12990),
            ("SKU-020", 8990),
            ("SKU-030", 24990),
        ];
        let produtos = itens
            .into_iter()
            .map(|(sku, preco)| {
                (
                    sku.to_owned(),
                    Produto {
                        sku: sku.to_owned(),
                        preco_centavos: preco,
                    },
                )
            })
            .collect();
        Self {
            produtos,
            consultas: 0,
        }
    }

    fn buscar(&mut self, sku: &str) -> Option<Produto> {
        self.consultas += 1;
        self.produtos.get(sku).cloned()
    }

    fn atualizar(&mut self, produto: Produto) {
        self.produtos.insert(produto.sku.clone(), produto);
    }
}

fn chave(sku: &str) -> String {
    format!("lab9:passo2:produto:{sku}")
}

async fn buscar(
    con: &mut redis::aio::ConnectionManager,
    repo: &mut Repositorio,
    sku: &str,
) -> Result<(Produto, bool), Box<dyn std::error::Error>> {
    let chave = chave(sku);
    let em_cache: Option<String> = con.get(&chave).await?;
    if let Some(json) = em_cache {
        if let Ok(produto) = serde_json::from_str(&json) {
            return Ok((produto, true));
        }
    }

    let produto = repo.buscar(sku).ok_or("produto ausente")?;
    let json = serde_json::to_string(&produto)?;
    let _: () = con.set_ex(&chave, json, TTL_SEGUNDOS).await?;
    Ok((produto, false))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let client = redis::Client::open(url)?;
    let mut con = client.get_connection_manager().await?;
    let mut repo = Repositorio::novo();

    let _: usize = con.del(chave("SKU-010")).await?;
    println!("passo 2: cache distribuido com redis");

    let (p, hit) = buscar(&mut con, &mut repo, "SKU-010").await?;
    println!(
        "SKU-010: {} preco={} db={}",
        if hit { "hit" } else { "miss" },
        p.preco_centavos,
        repo.consultas
    );
    let (p, hit) = buscar(&mut con, &mut repo, "SKU-010").await?;
    println!(
        "SKU-010: {} preco={} db={}",
        if hit { "hit" } else { "miss" },
        p.preco_centavos,
        repo.consultas
    );

    repo.atualizar(Produto {
        sku: "SKU-010".to_owned(),
        preco_centavos: 14990,
    });
    let removidas: usize = con.del(chave("SKU-010")).await?;
    println!("update SKU-010 preco=14990, chave removida={removidas}");

    let (p, hit) = buscar(&mut con, &mut repo, "SKU-010").await?;
    println!(
        "SKU-010: {} preco={} db={}",
        if hit { "hit" } else { "miss" },
        p.preco_centavos,
        repo.consultas
    );

    let ttl: i64 = con.ttl(chave("SKU-010")).await?;
    println!("ttl restante valido: {}", ttl > 0 && ttl <= TTL_SEGUNDOS as i64);
    let _: usize = con.del(chave("SKU-010")).await?;
    Ok(())
}
