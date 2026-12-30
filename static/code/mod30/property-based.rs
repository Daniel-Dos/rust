//! Propriedades e contrato de serializacao com proptest.
//!
//! Em vez de exemplos escolhidos a mao, o proptest gera entradas e tenta
//! falhar nas invariantes. Ao encontrar uma falha, ele reduz o caso ao menor
//! contraexemplo possivel.

use proptest::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Produto {
    pub sku: String,
    pub preco_centavos: i64,
}

fn normalizar_sku(bruto: &str) -> String {
    bruto.trim().to_ascii_uppercase().replace(' ', "-")
}

fn preco_com_desconto(preco: i64, percentual: u8) -> i64 {
    let percentual = percentual.min(50);
    preco - (preco * i64::from(percentual) / 100)
}

proptest! {
    #[test]
    fn roundtrip_json_preserva_o_produto(
        sku in "[A-Z0-9-]{1,16}",
        preco in 0i64..1_000_000,
    ) {
        let produto = Produto {
            sku,
            preco_centavos: preco,
        };
        let json = serde_json::to_string(&produto).unwrap();
        let voltou: Produto = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(produto, voltou);
    }

    #[test]
    fn normalizacao_e_idempotente(bruto in ".{0,40}") {
        let uma_vez = normalizar_sku(&bruto);
        let duas_vezes = normalizar_sku(&uma_vez);
        prop_assert_eq!(uma_vez, duas_vezes);
    }

    #[test]
    fn desconto_nunca_aumenta_o_preco(
        preco in 0i64..1_000_000,
        percentual in 0u8..=100u8,
    ) {
        let final_ = preco_com_desconto(preco, percentual);
        prop_assert!(final_ <= preco);
        prop_assert!(final_ >= 0);
    }
}
