// Passo 5: uma struct que guarda referência.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

// TODO 1: declare `Vitrine<'a>` com os campos `titulo: &'a str` e
// `produtos: &'a [Produto]`.
struct Vitrine;

// TODO 2: escreva `impl<'a> Vitrine<'a>` com um construtor `new`.
impl Vitrine {
    fn new(titulo: &str, produtos: &[Produto]) -> Self {
        let _ = (titulo, produtos);
        Vitrine
    }

    // TODO 3: devolva o produto mais caro como `Option<&'a Produto>`.
    fn destaque(&self) -> Option<&Produto> {
        None
    }
}

fn main() {
    let produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Teclado"),
            preco: 199.90,
        },
        Produto {
            id: 2,
            nome: String::from("Monitor"),
            preco: 1299.00,
        },
    ];

    let vitrine = Vitrine::new("Ofertas", &produtos);

    match vitrine.destaque() {
        Some(produto) => println!("destaque: {}", produto.nome),
        None => println!("sem destaque"),
    }

    // TODO 3: depois de implementar os campos, imprima o título e a quantidade.
    println!("vitrine pronta");
}
