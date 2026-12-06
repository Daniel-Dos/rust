// Laboratório, passo 4: tipos e operadores.
//
// Tarefa: calcule o IMC de Ana (`peso / altura²`) e imprima com
// duas casas decimais.

fn main() {
    let nome: &str = "Ana";
    let idade: u8 = 28;
    let altura: f64 = 1.68;
    let ativa: bool = true;

    println!("{nome} tem {idade} anos, {altura:.2} m. Ativa? {ativa}");
    println!("Nascimento aproximado: {}", 2026 - idade as u16);

    // TODO: defina o peso de Ana e calcule o IMC com `peso / (altura * altura)`.
    // Depois imprima o resultado com duas casas decimais usando `{:.2}`.
}
