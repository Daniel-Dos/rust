// Enums também aceitam `impl`, e `match` abre a variante.

#[derive(Debug)]
enum Comando {
    Sair,
    Mover { x: i32, y: i32 },
    Escrever(String),
}

impl Comando {
    // `match self` lê a variante sem mover o enum.
    fn nome(&self) -> &str {
        match self {
            Comando::Sair => "sair",
            Comando::Mover { .. } => "mover", // `..` ignora os campos
            Comando::Escrever(_) => "escrever", // `_` ignora o texto
        }
    }
}

fn main() {
    let comando = Comando::Mover { x: 10, y: 20 };
    println!("Comando: {}", comando.nome());

    // `match &comando` acessa os dados internos sem mover o enum.
    match &comando {
        Comando::Sair => println!("Encerrando"),
        Comando::Mover { x, y } => println!("Movendo para ({x}, {y})"),
        Comando::Escrever(texto) => println!("Escrevendo: {texto}"),
    }

    // As demais variantes continuam sendo do mesmo tipo `Comando`.
    for outro in [Comando::Sair, Comando::Escrever(String::from("bom dia"))] {
        println!("Outro comando: {}", outro.nome());
    }
}
