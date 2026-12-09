// Os três receptores: `&self`, `&mut self` e `self`.

struct Contador {
    valor: i32,
}

impl Contador {
    fn new() -> Self {
        Self { valor: 0 }
    }

    // `&self`: lê sem alterar.
    fn valor(&self) -> i32 {
        self.valor
    }

    // `&mut self`: altera a instância.
    fn incrementar(&mut self) {
        self.valor += 1;
    }

    // `self` sem `&` consome a instância.
    fn finalizar(self) -> i32 {
        self.valor
    }
}

fn main() {
    let mut contador = Contador::new();
    contador.incrementar();
    contador.incrementar();
    println!("Valor: {}", contador.valor());

    let final_ = contador.finalizar();
    println!("Final: {final_}");

    // Usar `contador` aqui seria erro: `finalizar` consumiu o valor.
    // O Módulo 04 explica ownership em detalhe.
}
