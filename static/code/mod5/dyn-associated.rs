// Com Item especificado, o trait associado pode virar trait object.

#[allow(dead_code)]
struct Produto {
    nome: String,
    preco: f64,
}

trait Colecao {
    type Item;

    fn primeiro(&self) -> Option<&Self::Item>;
    fn quantidade(&self) -> usize;
}

struct Catalogo {
    itens: Vec<Produto>,
}

impl Colecao for Catalogo {
    type Item = Produto;

    fn primeiro(&self) -> Option<&Self::Item> {
        self.itens.first()
    }

    fn quantidade(&self) -> usize {
        self.itens.len()
    }
}

// O chamador escolhe a implementação em tempo de execução.
fn descrever(colecao: &dyn Colecao<Item = Produto>) -> String {
    match colecao.primeiro() {
        Some(produto) => format!(
            "{} itens, primeiro: {}",
            colecao.quantidade(),
            produto.nome
        ),
        None => String::from("coleção vazia"),
    }
}

fn main() {
    let catalogo = Catalogo {
        itens: vec![Produto {
            nome: String::from("Teclado"),
            preco: 199.90,
        }],
    };

    println!("{}", descrever(&catalogo));
}
