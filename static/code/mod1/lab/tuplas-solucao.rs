// Solução de referência do passo 5.
//
// O tamanho faz parte do tipo: ao acrescentar a quinta temperatura, o
// tipo passa de `[f64; 4]` para `[f64; 5]`. A média é recalculada com o
// novo tamanho, porque `len()` acompanha o array.

fn main() {
    let coordenadas = (-23.55, -46.63);
    let (latitude, longitude) = coordenadas;
    println!("Lat: {latitude}, Lon: {longitude}");

    let temperaturas: [f64; 5] = [22.5, 23.8, 21.0, 24.2, 25.1];
    let soma: f64 = temperaturas.iter().sum();
    let media = soma / temperaturas.len() as f64;
    println!("Média: {media:.2} °C");
}
