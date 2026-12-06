// Laboratório — passo 5: tuplas e arrays.
//
// Tarefa: adicione uma temperatura ao array (lembre-se de atualizar
// o tipo) e recalcule a média.

fn main() {
    let coordenadas = (-23.55, -46.63);
    let (latitude, longitude) = coordenadas;
    println!("Lat: {latitude}, Lon: {longitude}");

    let temperaturas = [22.5, 23.8, 21.0, 24.2];
    let soma: f64 = temperaturas.iter().sum();
    let media = soma / temperaturas.len() as f64;
    println!("Média: {media:.2} °C");
}
