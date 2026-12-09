// Result separa o sucesso do erro sem exceções.

fn parse_idade(texto: &str) -> Result<u8, std::num::ParseIntError> {
    texto.parse::<u8>()
}

fn main() {
    match parse_idade("42") {
        Ok(idade) => println!("idade válida: {idade}"),
        Err(erro) => println!("idade inválida: {erro}"),
    }

    match parse_idade("abc") {
        Ok(idade) => println!("idade válida: {idade}"),
        Err(erro) => println!("idade inválida: {erro}"),
    }

    // unwrap_or evita o panic e define um valor padrão.
    let idade = parse_idade("x").unwrap_or(0);
    println!("idade padrão: {idade}");
}
