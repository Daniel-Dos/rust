// Um enum de erro cobre as falhas esperadas do domínio.

use std::fmt;
use std::num::ParseFloatError;

#[derive(Debug)]
enum ErroProduto {
    NomeVazio,
    PrecoInvalido(ParseFloatError),
}

impl fmt::Display for ErroProduto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroProduto::NomeVazio => write!(f, "o nome não pode ser vazio"),
            ErroProduto::PrecoInvalido(erro) => write!(f, "preço inválido: {erro}"),
        }
    }
}

impl std::error::Error for ErroProduto {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ErroProduto::NomeVazio => None,
            ErroProduto::PrecoInvalido(erro) => Some(erro),
        }
    }
}

// From permite usar ? direto no parse.
impl From<ParseFloatError> for ErroProduto {
    fn from(erro: ParseFloatError) -> Self {
        ErroProduto::PrecoInvalido(erro)
    }
}

fn criar(nome: &str, preco: &str) -> Result<(String, f64), ErroProduto> {
    if nome.trim().is_empty() {
        return Err(ErroProduto::NomeVazio);
    }

    let preco: f64 = preco.parse()?;
    Ok((nome.to_string(), preco))
}

fn main() {
    let casos = [("Teclado", "199.90"), ("", "10.0"), ("Mouse", "abc")];

    for (nome, preco) in casos {
        match criar(nome, preco) {
            Ok((nome, preco)) => println!("criado: {nome} por R$ {preco:.2}"),
            Err(erro) => println!("falha: {erro}"),
        }
    }
}
