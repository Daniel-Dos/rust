// Padrões aparecem em `let`, em parâmetros e em `for`.

#[derive(Debug)]
enum Forma {
    Circulo { raio: f64 },
    Retangulo { largura: f64, altura: f64 },
    Triangulo(f64, f64),
    Ponto,
}

#[derive(Debug)]
struct Pessoa {
    nome: String,
    idade: u32,
}

// Padrão em parâmetro de função: desmonta a tupla na entrada.
fn soma_par((a, b): (i32, i32)) -> i32 {
    a + b
}

fn main() {
    // Destructuring de tupla.
    let (a, b, c) = (1, "dois", 3.0);
    println!("{a} {b} {c}");

    // Destructuring de struct com field init shorthand.
    let pessoa = Pessoa {
        nome: String::from("Ana"),
        idade: 30,
    };
    let Pessoa { nome, idade } = pessoa;
    println!("{nome} tem {idade} anos");

    // Padrão em `for`: cada item é uma tupla.
    for (indice, valor) in [(0, "a"), (1, "b")] {
        println!("{indice}: {valor}");
    }

    println!("Soma do par: {}", soma_par((2, 5)));

    // Padrões aninhados: enum com variantes struct-like, tuple e unitária.
    let formas = [
        Forma::Circulo { raio: 1.0 },
        Forma::Retangulo {
            largura: 3.0,
            altura: 4.0,
        },
        Forma::Triangulo(6.0, 2.0),
        Forma::Ponto,
    ];

    for forma in &formas {
        let area = match forma {
            Forma::Circulo { raio } => 3.14 * raio * raio,
            Forma::Retangulo { largura, altura } => largura * altura,
            Forma::Triangulo(base, altura) => base * altura / 2.0,
            Forma::Ponto => 0.0,
        };
        println!("{forma:?} tem área {area:.2}");
    }

    // `..` ignora os campos que não interessam.
    let outra = Pessoa {
        nome: String::from("Bia"),
        idade: 25,
    };
    let Pessoa { nome, .. } = &outra;
    println!("Nome: {nome}");

    // Faixas, `|` e o curinga `_`.
    for n in [1, 4, 7, 10] {
        let classe = match n {
            1..=3 => "baixo",
            4 | 5 => "quatro ou cinco",
            6..=9 => "alto",
            _ => "fora",
        };
        println!("{n}: {classe}");
    }
}
