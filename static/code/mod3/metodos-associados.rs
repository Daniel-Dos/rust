// Construtor `new` e outras funções associadas.

struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Construtor convencional: não recebe `self` e devolve `Self`.
    fn new(largura: f64, altura: f64) -> Self {
        Self { largura, altura }
    }

    // Função associada extra: um quadrado é um caso especial.
    fn quadrado(lado: f64) -> Self {
        Self {
            largura: lado,
            altura: lado,
        }
    }

    fn area(&self) -> f64 {
        self.largura * self.altura
    }
}

fn main() {
    let retangulo = Retangulo::new(3.0, 4.0);
    let quadrado = Retangulo::quadrado(5.0);

    println!("Retângulo: área {}", retangulo.area());
    println!("Quadrado: área {}", quadrado.area());

    // `Self` e o nome do tipo são equivalentes dentro do `impl`.
    let outro = Retangulo::new(1.0, 2.0);
    println!("Outro: área {}", outro.area());
}
