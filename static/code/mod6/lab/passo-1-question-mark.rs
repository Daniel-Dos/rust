// Passo 1: propagar erros com ?.

#[derive(Debug)]
struct Usuario {
    nome: String,
    idade: u8,
}

// TODO 1: retorne Result<u8, ParseIntError> e use parse.
#[allow(dead_code)]
fn ler_idade(texto: &str) -> Result<u8, std::num::ParseIntError> {
    let _ = texto;
    Ok(0)
}

// TODO 2: use ? em ler_idade e devolva o usuário criado.
fn criar_usuario(nome: &str, idade: &str) -> Result<Usuario, std::num::ParseIntError> {
    let _ = (nome, idade);
    Ok(Usuario {
        nome: String::new(),
        idade: 0,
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
