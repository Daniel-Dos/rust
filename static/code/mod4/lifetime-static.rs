// 'static significa que a referência pode viver o programa inteiro.

fn main() {
    // Literais ficam no binário: o dado existe durante toda a execução.
    let literal: &'static str = "vive no binário";

    // String é dona do texto no heap; a referência a ela não é 'static.
    let dono = String::from("vive no heap");

    // Se você descomentar a linha abaixo, o compilador acusa E0597.
    // let local: &'static str = &dono;

    println!("{literal} | {dono}");
}
