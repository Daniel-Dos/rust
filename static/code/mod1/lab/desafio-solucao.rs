// Solução de referência do desafio do laboratório.
//
// Tente implementar um dos desafios antes de abrir este arquivo. Compare a
// sua versão com esta e observe o uso de `f64` nas divisões e da macro
// `println!` com formatação `{:.1}` e `{:.2}`.

fn main() {
    // Desafio 1: conversor de temperaturas
    let celsius = 30.0_f64;
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{celsius:.1} °C = {fahrenheit:.1} °F");

    let f_para_c = 86.0_f64;
    let celsius_de_volta = (f_para_c - 32.0) * 5.0 / 9.0;
    println!("{f_para_c:.1} °F = {celsius_de_volta:.1} °C");

    // Desafio 2: IMC (peso em kg, altura em metros)
    let peso = 72.0_f64;
    let altura = 1.75_f64;
    let imc = peso / (altura * altura);
    println!("IMC: {imc:.2}");

    // Desafio 3: tabuada
    let numero = 7;
    for i in 1..=10 {
        println!("{numero} x {i} = {}", numero * i);
    }
}
