// Passo 4: adicionar contexto com anyhow.

use anyhow::Result;

fn ler_idade(texto: &str) -> Result<u8> {
    // TODO 1: use parse com context e valide idade > 120 com bail!.
    let _ = texto;
    Ok(0)
}

// TODO 2: devolva Result<()> no main e use ? no lugar do match.
fn main() {
    println!("idade: {:?}", ler_idade("32"));
    println!("idade: {:?}", ler_idade("duzentos"));
}
