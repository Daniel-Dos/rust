// Com um único parâmetro de referência, a elision dispensa anotação.

fn main() {
    let frase = String::from("Rust é seguro");
    println!("{}", primeira(&frase));
    println!("{}", primeira("outra frase"));
}

// O compilador aplica a regra 2: o retorno herda o lifetime do único
// parâmetro de referência, equivalente a fn primeira<'a>(texto: &'a str) -> &'a str.
fn primeira(texto: &str) -> &str {
    match texto.find(' ') {
        Some(indice) => &texto[..indice],
        None => texto,
    }
}
