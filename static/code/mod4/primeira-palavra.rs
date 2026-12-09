// Devolver uma fatia liga o resultado ao dado original.

fn main() {
    let frase = String::from("Rust é seguro");
    let palavra = primeira_palavra(&frase);
    println!("primeira palavra: {palavra}");

    // Literais são &str, então a mesma função serve sem conversão.
    println!("literal: {}", primeira_palavra("outra frase"));
}

fn primeira_palavra(texto: &str) -> &str {
    match texto.find(' ') {
        Some(indice) => &texto[..indice],
        None => texto,
    }
}
