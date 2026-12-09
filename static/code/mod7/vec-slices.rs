// Ordenar, fatiar e janelas sem copiar o vetor.

fn main() {
    let mut notas = vec![7, 9, 5, 10, 8, 6, 7];

    notas.sort();
    notas.dedup();
    println!("ordenadas: {notas:?}");

    let (primeiras, restantes) = notas.split_at(3);
    println!("primeiras: {primeiras:?}");
    println!("restantes: {restantes:?}");

    for bloco in notas.chunks(2) {
        println!("bloco: {bloco:?}");
    }

    for par in notas.windows(2) {
        println!("janela: {par:?}");
    }

    match notas.binary_search(&8) {
        Ok(indice) => println!("8 está no índice {indice}"),
        Err(indice) => println!("8 entraria no índice {indice}"),
    }
}
