// Referências permitem usar o valor sem tirar a posse dele.

fn main() {
    let mut texto = String::from("Rust");

    let tamanho = medir(&texto);
    println!("\"{texto}\" tem {tamanho} bytes");

    adicionar_exclamacao(&mut texto);
    println!("depois da alteração: \"{texto}\"");
}

fn medir(s: &str) -> usize {
    s.len()
}

fn adicionar_exclamacao(s: &mut String) {
    s.push('!');
}
