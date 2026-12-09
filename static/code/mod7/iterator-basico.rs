// Iteradores são lazy: nada acontece até o consumo.

fn main() {
    let numeros = vec![1, 2, 3, 4, 5, 6];

    let pares: Vec<i32> = numeros
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("pares: {pares:?}");

    // O adaptador não executa sozinho; next() puxa um item por vez.
    let mut dobrados = numeros.iter().map(|n| n * 2);
    println!("primeiro: {:?}", dobrados.next());
    println!("segundo: {:?}", dobrados.next());

    // iter() empresta; into_iter() consome.
    let copia: Vec<i32> = numeros.iter().map(|n| n + 1).collect();
    println!("copia: {copia:?}");

    for numero in &numeros {
        print!("{numero} ");
    }
    println!();
}
