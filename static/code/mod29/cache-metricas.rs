use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Produto {
    sku: String,
    preco_centavos: i64,
}

#[derive(Default)]
struct MetricasCache {
    hits: AtomicU64,
    misses: AtomicU64,
    erros: AtomicU64,
    fallbacks: AtomicU64,
}

impl MetricasCache {
    fn hit(&self) {
        self.hits.fetch_add(1, Ordering::Relaxed);
    }
    fn miss(&self) {
        self.misses.fetch_add(1, Ordering::Relaxed);
    }
    fn erro(&self) {
        self.erros.fetch_add(1, Ordering::Relaxed);
        self.fallbacks.fetch_add(1, Ordering::Relaxed);
    }
    fn resumo(&self) -> String {
        format!(
            "hits={} misses={} erros={} fallbacks={}",
            self.hits.load(Ordering::Relaxed),
            self.misses.load(Ordering::Relaxed),
            self.erros.load(Ordering::Relaxed),
            self.fallbacks.load(Ordering::Relaxed)
        )
    }
}

struct Cache {
    con: redis::aio::ConnectionManager,
    metricas: Arc<MetricasCache>,
}

impl Cache {
    async fn novo(url: &str, metricas: Arc<MetricasCache>) -> Result<Self, Box<dyn std::error::Error>> {
        let client = redis::Client::open(url)?;
        let con = client.get_connection_manager().await?;
        Ok(Self { con, metricas })
    }

    async fn buscar(&mut self, sku: &str) -> Option<Produto> {
        let chave = format!("lab9:obs:produto:{sku}");
        let resposta: redis::RedisResult<Option<String>> = self.con.get(&chave).await;
        match resposta {
            Ok(Some(json)) => match serde_json::from_str(&json) {
                Ok(produto) => {
                    self.metricas.hit();
                    Some(produto)
                }
                Err(_) => {
                    self.metricas.miss();
                    None
                }
            },
            Ok(None) => {
                self.metricas.miss();
                None
            }
            Err(_) => {
                self.metricas.erro();
                None
            }
        }
    }

    async fn gravar(&mut self, produto: &Produto) -> bool {
        let chave = format!("lab9:obs:produto:{}", produto.sku);
        let json = match serde_json::to_string(produto) {
            Ok(json) => json,
            Err(_) => {
                self.metricas.erro();
                return false;
            }
        };
        let resposta: redis::RedisResult<()> = self.con.set_ex(&chave, json, 60).await;
        match resposta {
            Ok(()) => true,
            Err(_) => {
                self.metricas.erro();
                false
            }
        }
    }
}

fn buscar_no_banco(sku: &str) -> Produto {
    Produto {
        sku: sku.to_owned(),
        preco_centavos: 12990,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let metricas = Arc::new(MetricasCache::default());
    let mut cache = Cache::novo(&url, metricas.clone()).await?;

    let _: usize = cache.con.del("lab9:obs:produto:SKU-001").await?;

    // Miss: nao esta no cache, busca no banco e grava.
    if cache.buscar("SKU-001").await.is_none() {
        let produto = buscar_no_banco("SKU-001");
        cache.gravar(&produto).await;
        println!("1a busca: miss, veio do banco");
    }

    // Hit: le do cache.
    let produto = cache.buscar("SKU-001").await.expect("cache populado");
    println!("2a busca: hit, preco={}", produto.preco_centavos);

    // Simula a queda do Redis: porta fechada, timeout curto, fallback no banco.
    let cliente_fora = redis::Client::open("redis://127.0.0.1:1/")?;
    let conexao = tokio::time::timeout(
        Duration::from_millis(200),
        cliente_fora.get_multiplexed_async_connection(),
    )
    .await;
    if !matches!(conexao, Ok(Ok(_))) {
        metricas.erro();
        let _fallback = buscar_no_banco("SKU-001");
        println!("redis indisponivel: fallback no banco");
    }

    println!("metricas: {}", metricas.resumo());
    let _: usize = cache.con.del("lab9:obs:produto:SKU-001").await?;
    Ok(())
}
