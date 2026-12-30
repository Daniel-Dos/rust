use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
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
}

struct Entrada {
    produto: Produto,
    expira_em: Instant,
}

struct CacheMemoria {
    ttl: Duration,
    entradas: HashMap<String, Entrada>,
    hits: usize,
    misses: usize,
}

impl CacheMemoria {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entradas: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    fn buscar(&mut self, sku: &str, repo: &mut Repositorio) -> Option<Produto> {
        let agora = Instant::now();
        if let Some(entrada) = self.entradas.get(sku) {
            if entrada.expira_em > agora {
                self.hits += 1;
                return Some(entrada.produto.clone());
            }
            self.entradas.remove(sku);
        }
        self.misses += 1;
        let produto = repo.buscar(sku)?;
        self.entradas.insert(
            sku.to_owned(),
            Entrada {
                produto: produto.clone(),
                expira_em: agora + self.ttl,
            },
        );
        Some(produto)
    }

    fn invalidar(&mut self, sku: &str) {
        self.entradas.remove(sku);
    }
}

fn main() {
    let mut repo = Repositorio::novo();
    let mut cache = CacheMemoria::new(Duration::from_secs(60));
    println!("passo 1: cache em memoria");

    let p = cache.buscar("SKU-010", &mut repo).expect("produto");
    println!("SKU-010: miss preco={} db={}", p.preco_centavos, repo.consultas);
    let p = cache.buscar("SKU-010", &mut repo).expect("produto");
    println!("SKU-010: hit preco={} db={}", p.preco_centavos, repo.consultas);
    let p = cache.buscar("SKU-020", &mut repo).expect("produto");
    println!("SKU-020: miss preco={} db={}", p.preco_centavos, repo.consultas);

    cache.invalidar("SKU-010");
    println!("SKU-010 invalidado");
    let p = cache.buscar("SKU-010", &mut repo).expect("produto");
    println!("SKU-010: miss preco={} db={}", p.preco_centavos, repo.consultas);
    println!("hits={} misses={}", cache.hits, cache.misses);
}
