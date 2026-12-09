// Associated types deixam o trait dizer qual é o tipo dos itens.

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

struct Carrinho {
    itens: Vec<String>,
}

impl Colecao for Carrinho {
    type Item = String;

    fn primeiro(&self) -> Option<&Self::Item> {
        self.itens.first()
    }

    fn quantidade(&self) -> usize {
        self.itens.len()
    }
}

// O bound liga o tipo do item ao tipo esperado pela função.
fn nome_do_primeiro<C>(colecao: &C) -> Option<&str>
where
    C: Colecao<Item = Produto>,
{
    colecao.primeiro().map(|produto| produto.nome.as_str())
}

fn main() {
    let catalogo = Catalogo {
        itens: vec![Produto {
            nome: String::from("Teclado"),
            preco: 199.90,
        }],
    };
    let carrinho = Carrinho {
        itens: vec![String::from("Mouse")],
    };

    println!("{:?}", nome_do_primeiro(&catalogo));
    println!("{}", carrinho.quantidade());
}
