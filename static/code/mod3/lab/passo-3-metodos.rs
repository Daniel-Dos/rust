// Passo 3: transformar funções soltas em métodos.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    // TODO 1: implemente `new`, devolvendo `Self`.
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        let _ = (id, nome, preco);
        todo!()
    }

    // TODO 2: implemente `descricao(&self) -> String`.
    fn descricao(&self) -> String {
        todo!()
    }

    // TODO 3: implemente `aplicar_desconto(&mut self, percentual: f64)`.
    fn aplicar_desconto(&mut self, percentual: f64) {
        let _ = percentual;
    }
}

fn main() {
    let mut produto = Produto::new(1, "Teclado", 200.0);
    println!("{}", produto.descricao());

    produto.aplicar_desconto(10.0);
    println!("{}", produto.descricao());
}
