// Adaptadores combinam sem criar vetores intermediários.

fn main() {
    let frases = vec!["rust é rápido", "go é simples"];

    let palavras: Vec<&str> = frases
        .iter()
        .flat_map(|frase| frase.split_whitespace())
        .collect();

    println!("palavras: {palavras:?}");

    // filter_map transforma e descarta os None no mesmo passo.
    let validos: Vec<i32> = ["1", "x", "3"]
        .iter()
        .filter_map(|texto| texto.parse().ok())
        .collect();

    println!("validos: {validos:?}");

    let selecionados: Vec<i32> = (1..=10).skip(2).take(3).collect();
    println!("selecionados: {selecionados:?}");

    let letras = vec!['a', 'b', 'c'];
    let indices: Vec<(usize, char)> = letras.iter().copied().enumerate().collect();
    println!("indices: {indices:?}");

    let a = vec![1, 2];
    let b = vec![3, 4];
    let combinados: Vec<i32> = a.iter().chain(b.iter()).copied().collect();
    println!("combinados: {combinados:?}");

    let nomes = vec!["Ana", "Bia"];
    let idades = vec![30, 25];
    let pessoas: Vec<(&str, i32)> = nomes
        .iter()
        .copied()
        .zip(idades.iter().copied())
        .collect();

    println!("pessoas: {pessoas:?}");
}
