use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

trait Relogio {
    fn agora_ms(&self) -> u64;
}

struct RelogioFixo(u64);

impl Relogio for RelogioFixo {
    fn agora_ms(&self) -> u64 {
        self.0
    }
}

#[derive(Clone)]
struct Produto {
    sku: String,
    preco_centavos: i64,
}

trait ProdutoRepo {
    fn buscar(&self, sku: &str) -> Option<Produto>;
}

struct RepoFake {
    produtos: HashMap<String, Produto>,
    consultas: AtomicUsize,
}

impl RepoFake {
    fn novo(itens: &[(&str, i64)]) -> Self {
        let produtos = itens
            .iter()
            .map(|&(sku, preco)| {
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
            consultas: AtomicUsize::new(0),
        }
    }

    fn consultas(&self) -> usize {
        self.consultas.load(Ordering::SeqCst)
    }
}

impl ProdutoRepo for RepoFake {
    fn buscar(&self, sku: &str) -> Option<Produto> {
        self.consultas.fetch_add(1, Ordering::SeqCst);
        self.produtos.get(sku).cloned()
    }
}

fn normalizar_sku(bruto: &str) -> Option<String> {
    let limpo = bruto.trim().to_ascii_uppercase();
    if limpo.is_empty() || limpo.len() > 16 {
        return None;
    }
    let valido = limpo
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    valido.then_some(limpo)
}

fn preco_com_promocao(
    relogio: &dyn Relogio,
    repo: &dyn ProdutoRepo,
    sku_bruto: &str,
) -> Option<i64> {
    let sku = normalizar_sku(sku_bruto)?;
    let produto = repo.buscar(&sku)?;
    let hora = (relogio.agora_ms() / 3_600_000) % 24;
    if (9..17).contains(&hora) {
        Some(produto.preco_centavos * 90 / 100)
    } else {
        Some(produto.preco_centavos)
    }
}

fn main() {
    let repo = RepoFake::novo(&[("SKU-010", 12_990)]);
    println!("passo 1: testes deterministicos");
    println!("normalizacao: {}", normalizar_sku(" sku-010 ").unwrap());

    let manha = RelogioFixo(10 * 3_600_000);
    let promocao = preco_com_promocao(&manha, &repo, " sku-010 ").unwrap();
    println!(
        "promocao: preco={} consultas={}",
        promocao,
        repo.consultas()
    );

    let noite = RelogioFixo(20 * 3_600_000);
    let normal = preco_com_promocao(&noite, &repo, "SKU-010").unwrap();
    println!(
        "fora da promocao: preco={} consultas={}",
        normal,
        repo.consultas()
    );

    let invalido = preco_com_promocao(&manha, &repo, "sku 010");
    println!(
        "sku invalido: {:?} consultas={}",
        invalido,
        repo.consultas()
    );
}
