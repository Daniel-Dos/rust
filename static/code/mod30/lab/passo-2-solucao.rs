use proptest::prelude::*;
use proptest::strategy::Strategy;
use proptest::test_runner::TestRunner;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Produto {
    sku: String,
    preco_centavos: i64,
}

fn normalizar_sku(bruto: &str) -> String {
    bruto.trim().to_ascii_uppercase().replace(' ', "-")
}

fn preco_com_desconto(preco: i64, percentual: u8) -> i64 {
    let percentual = percentual.min(50);
    preco - (preco * i64::from(percentual) / 100)
}

fn main() {
    let mut runner = TestRunner::deterministic();

    let mut casos_normalizacao = 0;
    let texto = "[A-Za-z0-9 -]{0,40}".prop_map(|s: String| s).boxed();
    for _ in 0..200 {
        let bruto = texto
            .new_tree(&mut runner)
            .expect("gerar texto")
            .current();
        let uma_vez = normalizar_sku(&bruto);
        let duas_vezes = normalizar_sku(&uma_vez);
        assert_eq!(uma_vez, duas_vezes);
        casos_normalizacao += 1;
    }

    let mut casos_desconto = 0;
    let entrada = (0i64..1_000_000, 0u8..=100u8).boxed();
    for _ in 0..200 {
        let (preco, percentual) = entrada
            .new_tree(&mut runner)
            .expect("gerar preco e desconto")
            .current();
        let final_ = preco_com_desconto(preco, percentual);
        assert!(final_ <= preco);
        assert!(final_ >= 0);
        casos_desconto += 1;
    }

    let produto = Produto {
        sku: "SKU-010".to_owned(),
        preco_centavos: 12_990,
    };
    let json = serde_json::to_string(&produto).expect("serializar");
    let voltou: Produto = serde_json::from_str(&json).expect("desserializar");
    assert_eq!(produto, voltou);

    println!("passo 2: propriedades e contrato");
    println!("normalizacao: {casos_normalizacao} casos idempotentes");
    println!("desconto: {casos_desconto} casos validos");
    println!("roundtrip json: ok");
}
