// Passo 3: gerar o erro com thiserror.

use std::num::ParseFloatError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ErroProduto {
    // TODO 1: melhore a mensagem com #[error("o nome não pode ser vazio")].
    #[error("nome vazio")]
    NomeVazio,

    // TODO 2: use #[error("preço inválido: {0}")] e #[from].
    #[error("preço inválido")]
    PrecoInvalido(ParseFloatError),
}

fn criar(nome: &str, preco: &str) -> Result<(String, f64), ErroProduto> {
    if nome.trim().is_empty() {
        return Err(ErroProduto::NomeVazio);
    }

    // TODO 3: depois do #[from], troque o match por `let preco: f64 = preco.parse()?;`.
    let preco: f64 = match preco.parse() {
        Ok(preco) => preco,
        Err(erro) => return Err(ErroProduto::PrecoInvalido(erro)),
    };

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
