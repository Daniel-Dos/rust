// source() preserva a causa original do erro.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct ErroConfig {
    campo: &'static str,
    fonte: ParseIntError,
}

impl fmt::Display for ErroConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "valor inválido para {}", self.campo)
    }
}

impl Error for ErroConfig {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.fonte)
    }
}

fn ler_porta(texto: &str) -> Result<u16, ErroConfig> {
    let porta = match texto.parse::<u16>() {
        Ok(porta) => porta,
        Err(fonte) => {
            return Err(ErroConfig {
                campo: "porta",
                fonte,
            });
        }
    };

    Ok(porta)
}

fn main() {
    match ler_porta("abc") {
        Ok(porta) => println!("porta: {porta}"),
        Err(erro) => {
            println!("erro: {erro}");

            let mut causa = erro.source();
            while let Some(erro) = causa {
                println!("causa: {erro}");
                causa = erro.source();
            }
        }
    }
}
