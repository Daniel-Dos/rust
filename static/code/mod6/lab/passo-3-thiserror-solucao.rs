// Passo 3 (solução): gerar o erro com thiserror.

use std::num::ParseFloatError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ErroProduto {
    #[error("o nome não pode ser vazio")]
    NomeVazio,

    #[error("preço inválido: {0}")]
    PrecoInvalido(#[from] ParseFloatError),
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
