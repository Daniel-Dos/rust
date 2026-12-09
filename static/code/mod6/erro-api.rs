// Box<dyn Error> apaga o tipo concreto e aceita qualquer erro.

use std::error::Error;

#[derive(Debug)]
struct Config {
    nome: String,
    porta: u16,
}

fn criar_config(nome: &str, porta: &str) -> Result<Config, Box<dyn Error>> {
    if nome.trim().is_empty() {
        return Err("o nome da aplicação não pode ser vazio".into());
    }

    let porta: u16 = porta.parse()?;
    Ok(Config {
        nome: nome.to_string(),
        porta,
    })
}

fn main() {
    match criar_config("loja", "8080") {
        Ok(config) => println!("config: {} na porta {}", config.nome, config.porta),
        Err(erro) => println!("falha: {erro}"),
    }

    match criar_config("", "8080") {
        Ok(config) => println!("config: {} na porta {}", config.nome, config.porta),
        Err(erro) => println!("falha: {erro}"),
    }

    match criar_config("loja", "abc") {
        Ok(config) => println!("config: {} na porta {}", config.nome, config.porta),
        Err(erro) => println!("falha: {erro}"),
    }
}
