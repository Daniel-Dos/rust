// collect escolhe o tipo de saída pelo contexto.

use std::collections::HashMap;

fn main() {
    let dobros: Vec<i32> = (1..=5).map(|n| n * 2).collect();
    println!("dobros: {dobros:?}");

    let mapa: HashMap<i32, String> = vec![(1, "um"), (2, "dois")]
        .into_iter()
        .map(|(numero, nome)| (numero, nome.to_string()))
        .collect();
    println!("mapa: {mapa:?}");

    let letras: String = "rust".chars().collect();
    println!("letras: {letras}");

    // collect em Result para no primeiro erro.
    let numeros: Result<Vec<i32>, _> = ["1", "2", "x"]
        .iter()
        .map(|texto| texto.parse::<i32>())
        .collect();
    println!("numeros: {numeros:?}");

    let turbofish = (1..=3).collect::<Vec<i32>>();
    println!("turbofish: {turbofish:?}");
}
