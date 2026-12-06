// Laboratório, passo 5: tuplas e arrays.
//
// Tarefa: adicione uma temperatura ao array (lembre-se de atualizar
// o tipo) e recalcule a média.

fn main() {
    let coordenadas = (-23.55, -46.63);
    let (latitude, longitude) = coordenadas;
    println!("Lat: {latitude}, Lon: {longitude}");

    // O tamanho faz parte do tipo: `[f64; 4]` são quatro elementos.
    let temperaturas: [f64; 4] = [22.5, 23.8, 21.0, 24.2];
    // TODO: acrescente uma quinta temperatura e ajuste o tipo para `[f64; 5]`.
    // `iter().sum()` soma todos os elementos. Iteradores aparecem mais adiante.
    let soma: f64 = temperaturas.iter().sum();
    let media = soma / temperaturas.len() as f64;
    println!("Média: {media:.2} °C");
}
