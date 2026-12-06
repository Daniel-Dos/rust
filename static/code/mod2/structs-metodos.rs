// `impl` agrupa o comportamento da struct.

struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    // Função associada: não recebe `self`, é chamada como Produto::new(...).
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        Self {
            id,
            nome: nome.to_string(),
            preco,
        }
    }

    // `&self`: só lê. A instância continua existindo depois da chamada.
    fn resumo(&self) -> String {
        format!("#{} {} | R$ {:.2}", self.id, self.nome, self.preco)
    }

    // `&mut self`: pode alterar os campos.
    fn aplicar_desconto(&mut self, percentual: f64) {
        self.preco -= self.preco * percentual / 100.0;
    }
}

fn main() {
    let mut teclado = Produto::new(1, "Teclado", 200.0);
    println!("{}", teclado.resumo());

    // `teclado` é `mut` porque `aplicar_desconto` precisa de `&mut self`.
    teclado.aplicar_desconto(10.0);
    println!("Com desconto: {}", teclado.resumo());
}
