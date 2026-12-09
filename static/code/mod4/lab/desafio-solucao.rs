// Desafio (solução): um relatório que não copia o catálogo.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

#[derive(Debug)]
struct Relatorio<'a> {
    titulo: &'a str,
    produtos: &'a [Produto],
}

impl<'a> Relatorio<'a> {
    fn new(titulo: &'a str, produtos: &'a [Produto]) -> Self {
        Self { titulo, produtos }
    }

    fn total(&self) -> f64 {
        self.produtos.iter().map(|p| p.preco).sum()
    }

    fn mais_caro(&self) -> Option<&'a Produto> {
        self.produtos
            .iter()
            .max_by(|a, b| a.preco.total_cmp(&b.preco))
    }

    fn nomes(&self) -> Vec<&'a str> {
        self.produtos.iter().map(|p| p.nome.as_str()).collect()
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
            nome: String::from("Mouse"),
            preco: 89.90,
        },
    ];

    let relatorio = Relatorio::new("Catálogo", &produtos);

    println!("== {} ==", relatorio.titulo);
    println!("total: R$ {:.2}", relatorio.total());
    match relatorio.mais_caro() {
        Some(produto) => println!("mais caro: {}", produto.nome),
        None => println!("sem produtos"),
    }
    println!("nomes: {:?}", relatorio.nomes());
}
