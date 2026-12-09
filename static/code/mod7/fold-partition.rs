// Consumir um iterador produz um valor, não outro iterador.

fn main() {
    let numeros = vec![3, 8, 1, 10, 5];

    let soma: i32 = numeros.iter().sum();
    println!("soma: {soma}");

    let total = numeros.iter().fold(0, |acc, numero| acc + numero);
    println!("fold: {total}");

    let (pares, impares): (Vec<i32>, Vec<i32>) =
        numeros.iter().copied().partition(|numero| numero % 2 == 0);
    println!("pares: {pares:?}");
    println!("impares: {impares:?}");

    println!("maior: {:?}", numeros.iter().max_by_key(|numero| **numero));
    println!("algum > 9? {}", numeros.iter().any(|numero| *numero > 9));
    println!("todos > 0? {}", numeros.iter().all(|numero| *numero > 0));
    println!("posição do 10: {:?}", numeros.iter().position(|n| *n == 10));
    println!("primeiro > 7: {:?}", numeros.iter().find(|n| **n > 7));
}
