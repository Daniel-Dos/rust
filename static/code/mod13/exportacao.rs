mod dominio {
    // `#[macro_export]` publica a macro na raiz do crate.
    #[macro_export]
    macro_rules! centavos {
        ($reais:expr) => {
            $reais * 100
        };
    }
}

mod api {
    pub fn total(quantidade: i64) -> i64 {
        // `crate::` funciona a partir de qualquer módulo.
        crate::centavos!(quantidade) + 50
    }
}

// `$crate` aponta para o crate que definiu a macro, não para quem a usa.
// Sem ele, esta macro quebraria se o chamador estivesse em outro crate.
macro_rules! preco_formatado {
    ($reais:expr) => {
        format!(
            "R$ {},{:02}",
            $crate::centavos!($reais) / 100,
            $crate::centavos!($reais) % 100
        )
    };
}

fn main() {
    println!("raiz: {}", centavos!(3));
    println!("api: {}", api::total(2));
    println!("formatado: {}", preco_formatado!(3));
}
