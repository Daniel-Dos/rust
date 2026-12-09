// Sem anotação, o compilador não sabe de onde vem a referência devolvida.

fn main() {
    let a = String::from("longa");
    let b = "curta";

    let maior = mais_longa(&a, b);
    println!("maior: {maior}");
}

// 'a liga os dois parâmetros e o retorno: o resultado vale enquanto os dois
// argumentos estiverem vivos.
fn mais_longa<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
