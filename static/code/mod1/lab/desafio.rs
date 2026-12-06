// Desafio do laboratório: escolha UM dos três e complete os TODOs.
//
// 1. Conversor de temperaturas (Celsius <-> Fahrenheit).
// 2. Calculadora de IMC.
// 3. Tabuada formatada (de 1 a 10).
//
// O desafio 3 usa `for`, que será detalhado no Módulo 02. Tente mesmo assim.

fn main() {
    // Desafio 1: conversor de temperaturas
    let celsius = 30.0_f64;
    println!("Temperatura de entrada: {celsius:.1} °C");
    // TODO: converta para Fahrenheit e imprima com uma casa decimal.
    // Fórmula: F = C * 9 / 5 + 32.

    // Desafio 2: IMC (peso em kg, altura em metros)
    let peso = 72.0_f64;
    let altura = 1.75_f64;
    println!("Peso: {peso} kg | altura: {altura} m");
    // TODO: calcule o IMC com `peso / (altura * altura)` e imprima com
    // duas casas decimais usando `{:.2}`.

    // Desafio 3: tabuada
    let numero = 7;
    println!("Tabuada do {numero}");
    // TODO: imprima de 1 a 10 com `for i in 1..=10` e o produto
    // `numero * i`.
}
