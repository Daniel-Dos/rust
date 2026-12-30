use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

struct Repositorio {
    produtos: HashMap<String, Produto>,
    consultas: usize,
}

impl Repositorio {
    fn new() -> Self {
        let produto = Produto {
            sku: "SKU-001".to_owned(),
            nome: "Teclado mecanico".to_owned(),
            preco_centavos: 12990,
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

    fn atualizar(&mut self, produto: Produto) {
        self.produtos.insert(produto.sku.clone(), produto);
    }
}

struct CacheRedis {
    con: redis::aio::ConnectionManager,
    ttl_base_segundos: u64,
}

impl CacheRedis {
    async fn novo(url: &str, ttl_base_segundos: u64) -> Result<Self, Box<dyn std::error::Error>> {
        let client = redis::Client::open(url)?;
        let con = client.get_connection_manager().await?;
        Ok(Self {
            con,
            ttl_base_segundos,
        })
    }

    fn chave(sku: &str) -> String {
        // O prefixo carrega a versao do formato. Se o JSON mudar de forma
        // incompativel, suba para v2 em vez de tentar ler o valor antigo.
        format!("catalogo:v1:produto:{sku}")
    }

    fn ttl_com_jitter(&self, sku: &str) -> u64 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let jitter = (nanos as u64 + sku.len() as u64 * 17) % 60;
        self.ttl_base_segundos + jitter
    }

    async fn buscar(
        &mut self,
        repo: &mut Repositorio,
        sku: &str,
    ) -> Result<(Produto, bool), Box<dyn std::error::Error>> {
        let chave = Self::chave(sku);
        let em_cache: Option<String> = self.con.get(&chave).await?;
        if let Some(json) = em_cache {
            if let Ok(produto) = serde_json::from_str(&json) {
                return Ok((produto, true));
            }
        }

        let produto = repo.buscar(sku).ok_or("produto ausente")?;
        let json = serde_json::to_string(&produto)?;
        let ttl = self.ttl_com_jitter(sku);
        let _: () = self.con.set_ex(&chave, json, ttl).await?;
        Ok((produto, false))
    }

    async fn invalidar(&mut self, sku: &str) -> Result<usize, Box<dyn std::error::Error>> {
        Ok(self.con.del(Self::chave(sku)).await?)
    }

    async fn ttl(&mut self, sku: &str) -> Result<i64, Box<dyn std::error::Error>> {
        Ok(self.con.ttl(Self::chave(sku)).await?)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_owned());
    let mut cache = CacheRedis::novo(&url, 300).await?;
    let mut repo = Repositorio::new();

    let _: usize = cache.invalidar("SKU-001").await?;

    let (produto, hit) = cache.buscar(&mut repo, "SKU-001").await?;
    println!(
        "1a busca: hit={hit} preco={} db={}",
        produto.preco_centavos, repo.consultas
    );

    let (produto, hit) = cache.buscar(&mut repo, "SKU-001").await?;
    println!(
        "2a busca: hit={hit} preco={} db={}",
        produto.preco_centavos, repo.consultas
    );

    // Escrita no banco e invalidacao do cache na mesma operacao de negocio.
    repo.atualizar(Produto {
        sku: "SKU-001".to_owned(),
        nome: "Teclado mecanico".to_owned(),
        preco_centavos: 14990,
    });
    let removidas = cache.invalidar("SKU-001").await?;
    let (produto, hit) = cache.buscar(&mut repo, "SKU-001").await?;
    println!(
        "apos update: removidas={removidas} hit={hit} preco={} db={}",
        produto.preco_centavos, repo.consultas
    );

    let ttl = cache.ttl("SKU-001").await?;
    println!("ttl entre 300 e 360: {}", (300..=360).contains(&ttl));

    let _: usize = cache.invalidar("SKU-001").await?;
    Ok(())
}
