// Acesso por índice x acesso seguro com `.get()`.

fn main() {
    let numeros = vec![10, 20, 30];

    // Indexação: direta, devolve o valor. Se o índice não existir, o
    // programa entra em pânico em tempo de execução.
    println!("Primeiro: {}", numeros[0]);

    // `.get()` devolve `Option<&T>`: Some quando o índice existe,
    // None quando não existe. O programa continua.
    println!("Índice 1: {:?}", numeros.get(1)); // Some(20)
    println!("Índice 9: {:?}", numeros.get(9)); // None

    // Descomente a linha abaixo para ver o pânico:
    // println!("{}", numeros[9]); // index out of bounds
}
