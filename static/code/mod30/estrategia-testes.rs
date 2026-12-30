//! Testes deterministicos e isolados para o preco do catalogo.
//!
//! O relogio entra como dependencia e o repositorio e um fake com contador.
//! Nenhum teste depende de hora real, rede ou ordem de execucao.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub trait Relogio {
    fn agora_ms(&self) -> u64;
}

pub struct RelogioFixo(u64);

impl Relogio for RelogioFixo {
    fn agora_ms(&self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Produto {
    pub sku: String,
    pub preco_centavos: i64,
}

pub trait ProdutoRepo {
    fn buscar(&self, sku: &str) -> Option<Produto>;
}

pub struct RepoFalso {
    produtos: HashMap<String, Produto>,
    consultas: AtomicUsize,
}

impl RepoFalso {
    pub fn novo(itens: &[(&str, i64)]) -> Self {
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

    pub fn consultas(&self) -> usize {
        self.consultas.load(Ordering::SeqCst)
    }
}

impl ProdutoRepo for RepoFalso {
    fn buscar(&self, sku: &str) -> Option<Produto> {
        self.consultas.fetch_add(1, Ordering::SeqCst);
        self.produtos.get(sku).cloned()
    }
}

/// Normaliza o SKU da borda: remove espacos, troca para maiusculas e
/// rejeita entrada vazia, longa demais ou com caractere fora da allowlist.
pub fn normalizar_sku(bruto: &str) -> Option<String> {
    let limpo = bruto.trim().to_ascii_uppercase();
    if limpo.is_empty() || limpo.len() > 16 {
        return None;
    }
    let valido = limpo
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
    valido.then_some(limpo)
}

/// Aplica 10% de desconto entre 9h e 17h do relogio injetado.
pub fn preco_com_promocao(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_sku_com_espacos_e_minusculas() {
        assert_eq!(normalizar_sku(" sku-010 ").as_deref(), Some("SKU-010"));
    }

    #[test]
    fn rejeita_sku_vazio_ou_com_caractere_invalido() {
        assert_eq!(normalizar_sku("   "), None);
        assert_eq!(normalizar_sku("SKU 010"), None);
        assert_eq!(normalizar_sku("SKU_010"), None);
    }

    #[test]
    fn aplica_desconto_no_horario_de_promocao() {
        let repo = RepoFalso::novo(&[("SKU-010", 12_990)]);
        let relogio = RelogioFixo(10 * 3_600_000);

        assert_eq!(
            preco_com_promocao(&relogio, &repo, " sku-010 "),
            Some(11_691)
        );
        assert_eq!(repo.consultas(), 1);
    }

    #[test]
    fn fora_do_horario_mantem_o_preco() {
        let repo = RepoFalso::novo(&[("SKU-010", 12_990)]);
        let relogio = RelogioFixo(20 * 3_600_000);

        assert_eq!(preco_com_promocao(&relogio, &repo, "SKU-010"), Some(12_990));
        assert_eq!(repo.consultas(), 1);
    }

    #[test]
    fn sku_invalido_nao_consulta_o_repositorio() {
        let repo = RepoFalso::novo(&[("SKU-010", 12_990)]);
        let relogio = RelogioFixo(10 * 3_600_000);

        assert_eq!(preco_com_promocao(&relogio, &repo, "sku 010"), None);
        assert_eq!(repo.consultas(), 0);
    }
}
