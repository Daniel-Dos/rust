mod dominio {
    pub mod cliente {
        #[derive(Debug)]
        pub struct Cliente {
            pub nome: String,
        }
    }

    pub mod pedido {
        pub fn total() -> u32 {
            42
        }
    }

    // Reexporta um caminho curto para o restante do crate.
    pub use cliente::Cliente;
}

// `use` traz nomes para o escopo atual; `as` renomeia para evitar conflito.
use dominio::pedido as ped;
use dominio::Cliente;

fn main() {
    let c = Cliente {
        nome: String::from("Ana"),
    };

    println!("{} fez um pedido de {}", c.nome, ped::total());
}
