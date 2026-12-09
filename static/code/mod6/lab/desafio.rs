// Desafio: contar erros por categoria.
#![allow(dead_code, unused_mut)]

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Categoria {
    Nome,
    Preco,
}

#[derive(Debug)]
enum ErroProduto {
    NomeVazio,
    PrecoInvalido(ParseFloatError),
}

impl ErroProduto {
    // TODO 1: devolva Categoria::Nome ou Categoria::Preco.
    fn categoria(&self) -> Categoria {
        Categoria::Nome
    }
}

impl fmt::Display for ErroProduto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroProduto::NomeVazio => write!(f, "o nome não pode ser vazio"),
            ErroProduto::PrecoInvalido(erro) => write!(f, "preço inválido: {erro}"),
        }
    }
}

impl Error for ErroProduto {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErroProduto::NomeVazio => None,
            ErroProduto::PrecoInvalido(erro) => Some(erro),
        }
    }
}

impl From<ParseFloatError> for ErroProduto {
    fn from(erro: ParseFloatError) -> Self {
        ErroProduto::PrecoInvalido(erro)
    }
}

fn validar(nome: &str, preco: &str) -> Result<(String, f64), ErroProduto> {
    // TODO 2: valide nome vazio e faça parse do preço com ?.
    let _ = (nome, preco);
    Ok((String::new(), 0.0))
}

fn main() {
    let entradas = [
        ("Teclado", "199.90"),
        ("", "10.0"),
        ("Mouse", "abc"),
        ("", "x"),
    ];

    let mut contagem: HashMap<Categoria, u32> = HashMap::new();

    for (nome, preco) in entradas {
        if let Err(erro) = validar(nome, preco) {
            println!("falha: {erro}");
            // TODO 3: incremente a contagem da categoria do erro.
            let _ = erro.categoria();
        }
    }

    println!("{contagem:?}");
}
