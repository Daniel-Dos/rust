// Desafio: um relatório que não copia o catálogo.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

#[derive(Debug)]
#[allow(dead_code)]
struct Relatorio<'a> {
    titulo: &'a str,
    produtos: &'a [Produto],
}

// TODO 1: implemente `new`, `total(&self) -> f64`, `mais_caro(&self) -> Option<&'a Produto>`
// e `nomes(&self) -> Vec<&'a str>`.
impl Relatorio<'_> {
    fn new(titulo: &str, produtos: &[Produto]) -> Self {
        let _ = (titulo, produtos);
        Relatorio {
            titulo: "",
            produtos: &[],
        }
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

    // TODO 2: imprima título, total, mais caro e nomes.
    println!("{}", relatorio.titulo);
}
