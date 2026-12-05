// Laboratório — desafio final.
//
// Escolha UM dos desafios e implemente abaixo.
//
// 1. Conversor de temperaturas (Celsius <-> Fahrenheit).
// 2. Calculadora de IMC.
// 3. Tabuada formatada.

fn main() {
    // Desafio 1: conversor de temperaturas
    let celsius = 30.0_f64;
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{celsius:.1} °C = {fahrenheit:.1} °F");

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
