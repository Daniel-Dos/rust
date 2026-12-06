// Solução de referência do passo 4.
//
// Peso e altura precisam ser `f64` para a divisão manter as casas
// decimais. `{:.2}` formata o resultado com duas casas.

fn main() {
    let nome: &str = "Ana";
    let idade: u8 = 28;
    let altura: f64 = 1.68;
    let ativa: bool = true;

    println!("{nome} tem {idade} anos, {altura:.2} m. Ativa? {ativa}");
    println!("Nascimento aproximado: {}", 2026 - idade as u16);

    let peso: f64 = 62.0;
    let imc = peso / (altura * altura);
    println!("IMC de {nome}: {imc:.2}");
}
