// Solução de referência da prática 5: enums e `Option`.
//
// `match self` abre cada variante e liga os dados internos a nomes.
// `formas.get(5)` devolve `Option<&Forma>`, tratado com `if let`.

#[derive(Debug)]
enum Forma {
    Circulo(f64),
    Retangulo { largura: f64, altura: f64 },
}

impl Forma {
    fn area(&self) -> f64 {
        match self {
            Forma::Circulo(raio) => 3.14159 * raio * raio,
            Forma::Retangulo { largura, altura } => largura * altura,
        }
    }

    fn descricao(&self) -> String {
        match self {
            Forma::Circulo(raio) => format!("círculo de raio {raio}"),
            Forma::Retangulo { largura, altura } => {
                format!("retângulo {largura}x{altura}")
            }
        }
    }
}

fn main() {
    let formas = vec![
        Forma::Circulo(2.0),
        Forma::Retangulo {
            largura: 3.0,
            altura: 4.0,
        },
    ];

    for forma in &formas {
        println!("{}: área {:.2}", forma.descricao(), forma.area());
    }

    if let Some(forma) = formas.get(5) {
        println!("Forma no índice 5: {}", forma.descricao());
    } else {
        println!("Índice 5 vazio");
    }
}
