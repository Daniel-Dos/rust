// `Option<T>`: existe (`Some`) ou não existe (`None`).

fn main() {
    let numeros = vec![10, 20, 30];

    // `.get()` devolve Option<&i32>.
    let talvez = numeros.get(1);

    // `match` trata os dois casos e deixa claro o que fazer em cada um.
    match talvez {
        Some(numero) => println!("Achei: {numero}"),
        None => println!("Índice vazio"),
    }

    // `if let` é o atalho quando só um caso interessa.
    if let Some(numero) = numeros.get(9) {
        println!("Achei: {numero}");
    } else {
        println!("Índice 9 não existe");
    }

    // `unwrap_or` devolve um valor padrão quando não há valor.
    let apelido: Option<&str> = None;
    println!("Nome: {}", apelido.unwrap_or("anônimo"));

    // `unwrap()` compila, mas entra em pânico se o valor for None.
    // Descomente para ver:
    // println!("{}", numeros.get(9).unwrap());
}
