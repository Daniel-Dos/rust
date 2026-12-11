// src/lib.rs
// Um teste unitário verifica uma unidade e pode alcançar itens privados.

pub fn calcular_desconto(preco: f64, percentual: f64) -> Result<f64, String> {
    if !(0.0..=100.0).contains(&percentual) {
        return Err("percentual fora de 0..=100".to_string());
    }
    Ok(preco * (1.0 - percentual / 100.0))
}

// Função privada: só o módulo `tests` a enxerga, via `use super::*`.
fn normalizar(nome: &str) -> String {
    nome.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desconto_de_dez_por_cento_reduz_o_preco() {
        let preco = calcular_desconto(200.0, 10.0).unwrap();
        assert!((preco - 180.0).abs() < 1e-9);
    }

    #[test]
    fn percentual_invalido_retorna_erro() {
        assert!(calcular_desconto(100.0, 120.0).is_err());
    }

    #[test]
    fn normaliza_espacos_e_maiusculas() {
        assert_eq!(normalizar("  Teclado  "), "teclado");
    }

    #[test]
    fn preco_nao_muda_com_percentual_zero() {
        let preco = calcular_desconto(50.0, 0.0).unwrap();
        assert_ne!(preco, 0.0);
        assert_eq!(preco, 50.0);
    }
}
