// Métodos moram no tipo; funções soltas ficam espalhadas.

struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Getter: só lê o campo.
    fn largura(&self) -> f64 {
        self.largura
    }

    fn area(&self) -> f64 {
        self.largura * self.altura
    }

    // `&mut self` altera a instância e devolve `&mut Self` para encadear.
    fn escalar(&mut self, fator: f64) -> &mut Self {
        self.largura *= fator;
        self.altura *= fator;
        self
    }
}

// Um segundo bloco `impl` divide o comportamento do mesmo tipo.
impl Retangulo {
    fn eh_quadrado(&self) -> bool {
        (self.largura - self.altura).abs() < f64::EPSILON
    }
}

struct Ponto {
    x: f64,
    y: f64,
}

impl Ponto {
    fn distancia(&self, outro: &Ponto) -> f64 {
        let dx = self.x - outro.x;
        let dy = self.y - outro.y;
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    let mut retangulo = Retangulo {
        largura: 3.0,
        altura: 4.0,
    };

    println!("Largura: {}", retangulo.largura());
    println!("Área: {}", retangulo.area());
    println!("É quadrado? {}", retangulo.eh_quadrado());

    // Encadeamento: cada `escalar` devolve `&mut Self`.
    retangulo.escalar(2.0).escalar(0.5);
    println!("Área após encadear: {}", retangulo.area());

    // Autoref: as duas chamadas são equivalentes.
    let p1 = Ponto { x: 0.0, y: 0.0 };
    let p2 = Ponto { x: 3.0, y: 4.0 };
    println!("Distância: {}", p1.distancia(&p2));
    println!("Distância com autoref explícito: {}", (&p1).distancia(&p2));
}
