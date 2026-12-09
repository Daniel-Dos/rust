// Uma fatia é uma referência a um trecho contíguo: ponteiro mais tamanho.

fn main() {
    let texto = String::from("Rust é seguro");

    let primeira = &texto[..4];
    let ultima = &texto[8..];
    let tudo = &texto[..];

    println!("primeira = {primeira}");
    println!("última = {ultima}");
    println!("tudo = {tudo}");

    println!("bytes = {}", texto.len());
    println!("caracteres = {}", texto.chars().count());
}
