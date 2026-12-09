// Uma struct pode guardar referência, desde que declare o lifetime.

#[derive(Debug)]
struct Trecho<'a> {
    texto: &'a str,
}

impl<'a> Trecho<'a> {
    fn new(texto: &'a str) -> Self {
        Trecho { texto }
    }

    // `&self` tem o lifetime de `self`; o retorno aponta para os dados
    // originais, então usa 'a.
    fn primeira_palavra(&self) -> &'a str {
        match self.texto.find(' ') {
            Some(indice) => &self.texto[..indice],
            None => self.texto,
        }
    }
}

fn main() {
    let frase = String::from("Rust é seguro");
    let trecho = Trecho::new(&frase[..7]);

    println!("{trecho:?} -> {}", trecho.primeira_palavra());
}
