// O ? devolve o erro cedo e entrega o valor no caminho feliz.

#[derive(Debug)]
struct Usuario {
    nome: String,
    idade: u8,
}

fn criar_usuario(nome: &str, idade: &str) -> Result<Usuario, std::num::ParseIntError> {
    let idade: u8 = idade.parse()?;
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
