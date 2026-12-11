// Módulos inline: cada `mod` cria um escopo e um namespace.

mod estoque {
    // Struct pública, mas com campo privado: o módulo controla a construção.
    pub struct Produto {
        pub nome: String,
        preco: f64,
    }

    impl Produto {
        // Função pública que usa a função privada `validar` internamente.
        pub fn novo(nome: &str, preco: f64) -> Self {
            assert!(validar(preco), "preço inválido");
            Produto {
                nome: nome.to_string(),
                preco,
            }
        }

        pub fn preco(&self) -> f64 {
            self.preco
        }
    }

    // `pub(crate)` é visível em todo o crate, mas não fora dele.
    pub(crate) fn validar(preco: f64) -> bool {
        preco > 0.0
    }

    pub mod relatorio {
        // `super` sobe um nível, de `relatorio` para `estoque`.
        use super::Produto;

        pub fn total(produtos: &[Produto]) -> f64 {
            produtos.iter().map(Produto::preco).sum()
        }
    }
}

mod caixa {
    // `pub(super)` só é visível no módulo pai, aqui a raiz do crate.
    pub(super) fn fechar() {
        println!("Caixa fechada");
    }
}

// `pub use` encurta o caminho para quem usa o crate.
pub use estoque::Produto;

fn main() {
    let p = Produto::novo("Teclado", 150.0);

    // Caminho absoluto a partir da raiz do crate.
    let total = crate::estoque::relatorio::total(&[p]);
    println!("Total: {total}");

    caixa::fechar();
}
