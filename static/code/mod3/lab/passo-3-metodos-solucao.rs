// Passo 3 (solução): transformar funções soltas em métodos.

#[derive(Debug)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        Self {
            id,
            nome: nome.to_string(),
            preco,
        }
    }

    fn descricao(&self) -> String {
        format!("#{} {} | R$ {:.2}", self.id, self.nome, self.preco)
    }

    fn aplicar_desconto(&mut self, percentual: f64) {
        self.preco -= self.preco * percentual / 100.0;
    }
}

fn main() {
    let mut produto = Produto::new(1, "Teclado", 200.0);
    println!("{}", produto.descricao());

    produto.aplicar_desconto(10.0);
    println!("{}", produto.descricao());
}
