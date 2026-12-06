// Prática 5: enums e `Option`, áreas de formas.
//
// Tarefas:
//   1. implemente `area()` com `match` para as duas variantes;
//   2. implemente `descricao()` devolvendo um texto curto;
//   3. crie um `Vec<Forma>`, percorra com `&` e imprima;
//   4. trate `.get(5)` com `if let`.

// Os campos ainda não são lidos porque `area()` e `descricao()` são TODOs.
#[allow(dead_code)]
#[derive(Debug)]
enum Forma {
    Circulo(f64),
    Retangulo { largura: f64, altura: f64 },
}

#[allow(dead_code)]
impl Forma {
    fn area(&self) -> f64 {
        // TODO 1: círculo usa 3.14159 * raio * raio; retângulo usa base * altura.
        0.0
    }

    fn descricao(&self) -> String {
        // TODO 2: "círculo de raio 2" ou "retângulo 3x4".
        String::from("forma")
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

    // TODO 3: percorra `&formas` e imprima descrição e área com `{:.2}`.
    println!("Total de formas: {}", formas.len());

    // TODO 4: use `if let Some(forma) = formas.get(5)` e trate o `else`.
    println!("{formas:?}");
}
