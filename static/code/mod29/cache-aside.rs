use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

#[derive(Default)]
struct Repositorio {
    consultas: usize,
}

impl Repositorio {
    fn buscar(&mut self, sku: &str) -> Option<Produto> {
        self.consultas += 1;
        // Simula o banco: SKU-001 existe e SKU-999 nao existe.
        match sku {
            "SKU-001" => Some(Produto {
                sku: "SKU-001".to_owned(),
                nome: "Teclado mecanico".to_owned(),
                preco_centavos: 12990,
            }),
            _ => None,
        }
    }
}

struct Entrada {
    valor: Produto,
    expira_em: Instant,
}

struct CacheLocal {
    ttl: Duration,
    entradas: HashMap<String, Entrada>,
    hits: usize,
    misses: usize,
}

impl CacheLocal {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entradas: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    // Cache-aside: le do cache; se nao houver ou expirou, busca na fonte
    // de verdade e grava o resultado de volta.
    fn buscar_ou_carregar(
        &mut self,
        sku: &str,
        repositorio: &mut Repositorio,
    ) -> Option<Produto> {
        let agora = Instant::now();
        if let Some(entrada) = self.entradas.get(sku) {
            if entrada.expira_em > agora {
                self.hits += 1;
                return Some(entrada.valor.clone());
            }
            self.entradas.remove(sku);
        }

        self.misses += 1;
        let produto = repositorio.buscar(sku)?;
        self.entradas.insert(
            sku.to_owned(),
            Entrada {
                valor: produto.clone(),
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
    let mut repo = Repositorio::default();
    let mut cache = CacheLocal::new(Duration::from_secs(60));

    let primeiro = cache.buscar_ou_carregar("SKU-001", &mut repo).unwrap();
    println!(
        "1a busca: {} | consultas={}",
        primeiro.nome, repo.consultas
    );

    let segundo = cache.buscar_ou_carregar("SKU-001", &mut repo).unwrap();
    println!(
        "2a busca: {} | consultas={}",
        segundo.nome, repo.consultas
    );

    let inexistente = cache.buscar_ou_carregar("SKU-999", &mut repo);
    println!(
        "SKU-999 existe: {} | consultas={}",
        inexistente.is_some(),
        repo.consultas
    );

    cache.invalidar("SKU-001");
    let terceiro = cache.buscar_ou_carregar("SKU-001", &mut repo).unwrap();
    println!(
        "apos invalidar: {} | consultas={}",
        terceiro.nome, repo.consultas
    );
    println!("hits={} misses={}", cache.hits, cache.misses);
}
