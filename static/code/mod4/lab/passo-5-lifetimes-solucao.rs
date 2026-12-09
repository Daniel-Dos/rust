// Passo 5 (solução): uma struct que guarda referência.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

#[derive(Debug)]
struct Vitrine<'a> {
    titulo: &'a str,
    produtos: &'a [Produto],
}

impl<'a> Vitrine<'a> {
    fn new(titulo: &'a str, produtos: &'a [Produto]) -> Self {
        Self { titulo, produtos }
    }

    // O retorno aponta para os dados originais, então usa 'a.
    fn destaque(&self) -> Option<&'a Produto> {
        self.produtos
            .iter()
            .max_by(|a, b| a.preco.total_cmp(&b.preco))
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

    println!("{} itens em {}", vitrine.produtos.len(), vitrine.titulo);
}
