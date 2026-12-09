// impl Iterator no retorno e IntoIterator para tipos próprios.

fn pares_ate(limite: u32) -> impl Iterator<Item = u32> {
    (0..=limite).filter(|numero| numero % 2 == 0)
}

struct Loja {
    produtos: Vec<String>,
}

impl IntoIterator for Loja {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.produtos.into_iter()
    }
}

fn main() {
    let pares: Vec<u32> = pares_ate(10).collect();
    println!("pares: {pares:?}");

    let loja = Loja {
        produtos: vec![String::from("Teclado"), String::from("Mouse")],
    };

    for produto in loja {
        println!("produto: {produto}");
    }
}
