// Passo 1 (solução): propagar erros com ?.

#[derive(Debug)]
struct Usuario {
    nome: String,
    idade: u8,
}

fn ler_idade(texto: &str) -> Result<u8, std::num::ParseIntError> {
    texto.parse::<u8>()
}

fn criar_usuario(nome: &str, idade: &str) -> Result<Usuario, std::num::ParseIntError> {
    let idade = ler_idade(idade)?;
    Ok(Usuario {
        nome: nome.to_string(),
        idade,
    })
}

fn main() {
    match criar_usuario("Ana", "32") {
        Ok(usuario) => println!("criado: {} com {} anos", usuario.nome, usuario.idade),
        Err(erro) => println!("falha: {erro}"),
    }

    match criar_usuario("Bruno", "duzentos") {
        Ok(usuario) => println!("criado: {} com {} anos", usuario.nome, usuario.idade),
        Err(erro) => println!("falha: {erro}"),
    }
}
