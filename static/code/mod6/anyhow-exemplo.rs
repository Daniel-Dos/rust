// anyhow adiciona contexto e apaga o tipo do erro na aplicação.

use anyhow::{bail, Context, Result};

fn ler_idade(texto: &str) -> Result<u8> {
    let idade: u8 = texto
        .parse()
        .context("idade deve ser um número entre 0 e 255")?;

    if idade > 120 {
        bail!("idade {idade} parece improvável");
    }

    Ok(idade)
}

fn main() -> Result<()> {
    let idade = ler_idade("32").context("falha ao ler a idade do usuário")?;
    println!("idade: {idade}");

    if let Err(erro) = ler_idade("duzentos") {
        println!("erro: {erro:#}");
    }

    Ok(())
}
