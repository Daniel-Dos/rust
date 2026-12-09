// Passo 2: erro de domínio com Display, Error e From.

use std::fmt;
use std::num::ParseFloatError;

#[allow(dead_code)]
#[derive(Debug)]
enum ErroProduto {
    NomeVazio,
    PrecoInvalido(ParseFloatError),
}

impl fmt::Display for ErroProduto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO 1: escreva uma mensagem diferente para cada variante.
        write!(f, "erro ao criar produto")
    }
}

impl std::error::Error for ErroProduto {
    // TODO 2: devolva Some(causa) quando for PrecoInvalido.
}

impl From<ParseFloatError> for ErroProduto {
    // TODO 3: embale o erro em PrecoInvalido.
    fn from(_erro: ParseFloatError) -> Self {
        ErroProduto::NomeVazio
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
