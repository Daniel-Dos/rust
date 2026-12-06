// Enums: um tipo que assume uma entre várias formas.
// Cada variante pode carregar dados diferentes.

#[derive(Debug)]
enum Comando {
    Sair,                     // sem dados
    Mover { x: i32, y: i32 }, // campos nomeados, como em uma struct
    Escrever(String),         // carrega um texto
    MudarCor(u8, u8, u8),     // carrega três números
}

// `impl` também funciona em enums.
impl Comando {
    fn nome(&self) -> &str {
        match self {
            Comando::Sair => "sair",
            Comando::Mover { .. } => "mover",
            Comando::Escrever(_) => "escrever",
            Comando::MudarCor(..) => "mudar cor",
        }
    }
}

fn main() {
    let comandos = vec![
        Comando::Mover { x: 10, y: 20 },
        Comando::Escrever(String::from("Olá, Rust!")),
        Comando::MudarCor(255, 128, 0),
        Comando::Sair,
    ];

    for comando in &comandos {
        println!("Comando: {}", comando.nome());
    }

    // `match` abre a variante e acessa os dados de dentro dela.
    let escolhido = Comando::Escrever(String::from("bom dia"));
    match &escolhido {
        Comando::Sair => println!("Encerrando"),
        Comando::Mover { x, y } => println!("Movendo para ({x}, {y})"),
        Comando::Escrever(texto) => println!("Escrevendo: {texto}"),
        Comando::MudarCor(r, g, b) => println!("Nova cor: ({r}, {g}, {b})"),
    }

    // `Option<T>` representa um valor que pode existir (`Some`) ou não (`None`).
    // Não existe `null` em Rust.
    let numeros = vec![10, 20, 30];
    let talvez = numeros.get(1); // Option<&i32>

    match talvez {
        Some(numero) => println!("Achei: {numero}"),
        None => println!("Índice vazio"),
    }

    // `if let` é o atalho quando só um caso interessa.
    if let Some(numero) = numeros.get(9) {
        println!("Achei: {numero}");
    } else {
        println!("Índice 9 não existe");
    }

    // `unwrap_or` usa um valor padrão quando não há valor.
    let apelido: Option<&str> = None;
    let exibido = apelido.unwrap_or("anônimo");
    println!("Nome exibido: {exibido}");

    // `unwrap()` compila, mas entra em pânico quando o valor é `None`.
    // Prefira `match`, `if let` ou `unwrap_or` até saber quando ele é seguro.
    // let perigoso = numeros.get(9).unwrap(); // pânico!
}
