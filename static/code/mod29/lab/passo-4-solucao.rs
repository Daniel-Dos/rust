use std::collections::HashMap;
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

struct Repositorio {
    produtos: HashMap<String, Produto>,
    consultas: usize,
}

impl Repositorio {
    fn novo() -> Self {
        let produto = Produto {
            sku: "SKU-030".to_owned(),
            preco_centavos: 24990,
        };
        Self {
            produtos: HashMap::from([(produto.sku.clone(), produto)]),
            consultas: 0,
        }
    }
    fn buscar(&mut self, sku: &str) -> Option<Produto> {
        self.consultas += 1;
        self.produtos.get(sku).cloned()
    }
}

struct Cache {
    con: redis::aio::ConnectionManager,
    prefixo: String,
    metricas: Arc<MetricasCache>,
}

impl Cache {
    async fn novo(
        url: &str,
        prefixo: &str,
        metricas: Arc<MetricasCache>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let client = redis::Client::open(url)?;
        let con = client.get_connection_manager().await?;
        Ok(Self {
            con,
            prefixo: prefixo.to_owned(),
            metricas,
        })
    }

    fn chave(&self, sku: &str) -> String {
        format!("{}:produto:{sku}", self.prefixo)
    }

    async fn buscar(&mut self, sku: &str) -> Option<Produto> {
        let chave = self.chave(sku);
        match self.con.get::<_, Option<String>>(&chave).await {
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
        let chave = self.chave(&produto.sku);
        let json = match serde_json::to_string(produto) {
            Ok(json) => json,
            Err(_) => {
                self.metricas.erro();
                return false;
            }
        };
        match self.con.set_ex::<_, _, ()>(&chave, json, 60).await {
            Ok(()) => true,
            Err(_) => {
                self.metricas.erro();
                false
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let prefixo = format!("lab9:passo4:{}", std::process::id());
    let metricas = Arc::new(MetricasCache::default());
    let mut cache = Cache::novo(&url, &prefixo, metricas.clone()).await?;
    let mut repo = Repositorio::novo();

    let _: usize = cache.con.del(cache.chave("SKU-030")).await?;
    println!("passo 4: observabilidade e isolamento");

    let produto = match cache.buscar("SKU-030").await {
        Some(produto) => produto,
        None => {
            let produto = repo.buscar("SKU-030").ok_or("produto ausente")?;
            cache.gravar(&produto).await;
            produto
        }
    };
    println!(
        "SKU-030: miss preco={} db={}",
        produto.preco_centavos, repo.consultas
    );

    let produto = cache.buscar("SKU-030").await.expect("cache populado");
    println!(
        "SKU-030: hit preco={} db={}",
        produto.preco_centavos, repo.consultas
    );

    // Fora do ar: conexao recusada e timeout curto, sem derrubar a API.
    let cliente_fora = redis::Client::open("redis://127.0.0.1:1/")?;
    let conexao = tokio::time::timeout(
        Duration::from_millis(200),
        cliente_fora.get_multiplexed_async_connection(),
    )
    .await;
    if !matches!(conexao, Ok(Ok(_))) {
        metricas.erro();
        let _fallback = repo.buscar("SKU-030");
        println!(
            "redis indisponivel: erro={} fallback={}",
            metricas.erros.load(Ordering::Relaxed),
            metricas.fallbacks.load(Ordering::Relaxed)
        );
    }
    println!("metricas: {}", metricas.resumo());

    // Teste com prefixo proprio: so apaga o que este processo criou.
    let chave_teste = format!("{prefixo}:teste:SKU-900");
    let _: () = cache.con.set_ex(&chave_teste, "ok", 30).await?;
    let removidas: usize = cache.con.del(&chave_teste).await?;
    println!("chave de teste removida: {removidas}");

    let _: usize = cache.con.del(cache.chave("SKU-030")).await?;
    Ok(())
}
