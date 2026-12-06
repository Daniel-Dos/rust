// Vetores: `Vec<T>` guarda uma sequência de valores do mesmo tipo.
// Diferente do array, o vetor pode crescer e encolher.

fn main() {
    // Duas formas de criar. `Vec::new()` começa vazio; os `push` abaixo
    // já bastariam para o compilador inferir o tipo, mas anotamos para
    // deixar claro.
    let mut numeros: Vec<i32> = Vec::new();
    numeros.push(10);
    numeros.push(20);
    numeros.push(30);
    println!("Vetor: {numeros:?}"); // [10, 20, 30]

    // A macro `vec!` cria um vetor já preenchido.
    let frutas = vec!["manga", "uva", "caju"];
    println!("Frutas: {frutas:?} | total: {}", frutas.len());

    // Remover o último elemento devolve um `Option<T>`.
    let ultimo = numeros.pop();
    println!("Removido: {ultimo:?}"); // Some(30)

    // Acesso por índice: rápido, mas entra em pânico se o índice não existir.
    println!("Primeiro: {}", numeros[0]);

    // Acesso com `.get()`: devolve `Option<&T>` em vez de entrar em pânico.
    println!("Índice 1: {:?}", numeros.get(1)); // Some(20)
    println!("Índice 9: {:?}", numeros.get(9)); // None

    // Iterar emprestando (`&`): o vetor continua válido depois do laço.
    for numero in &numeros {
        println!("Número: {numero}");
    }
    println!("O vetor ainda tem {} itens", numeros.len());

    // Iterar com `&mut` permite alterar cada item no lugar.
    // O `*` acessa o valor por trás da referência.
    for numero in &mut numeros {
        *numero += 1;
    }
    println!("Depois do incremento: {numeros:?}");

    // Regra de ouro: enquanto existe um empréstimo `&`, não se pode criar
    // um `&mut`. Este código NÃO compila:
    //
    // let primeiro = &numeros[0];
    // numeros.push(99);          // erro: não pode emprestar como mutável
    // println!("{primeiro}");
}
