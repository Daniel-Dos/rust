// thiserror gera Display, Error e From a partir de atributos.

use thiserror::Error;

#[derive(Debug, Error)]
enum ErroProduto {
    #[error("o nome não pode ser vazio")]
    NomeVazio,

    #[error("preço inválido: {0}")]
    PrecoInvalido(#[from] std::num::ParseFloatError),

    #[error("produto {0} não encontrado")]
    NaoEncontrado(u32),
}

fn criar(nome: &str, preco: &str) -> Result<(), ErroProduto> {
    if nome.trim().is_empty() {
        return Err(ErroProduto::NomeVazio);
    }

    let _preco: f64 = preco.parse()?;
    Ok(())
}

fn buscar(id: u32) -> Result<String, ErroProduto> {
    if id == 0 {
        return Err(ErroProduto::NaoEncontrado(id));
    }

    Ok(format!("produto {id}"))
}

fn main() {
    if let Err(erro) = criar("", "10.0") {
        println!("{erro}");
    }

    if let Err(erro) = criar("Teclado", "abc") {
        println!("{erro}");
    }

    if let Err(erro) = buscar(0) {
        println!("{erro}");
    }
}
