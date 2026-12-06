// Shadowing: redeclarar uma variável com `let` cria outra variável,
// que pode inclusive mudar de tipo. Diferente de `mut`, que só permite
// alterar o valor mantendo o mesmo tipo.

fn main() {
    let x = 5;
    let x = x + 1; // nova variável, sombreando a anterior
    println!("x depois do primeiro shadowing: {x}");

    let x = x * 2;
    println!("x depois do segundo shadowing: {x}");

    // O tipo também pode mudar no shadowing:
    let espacos = "   ";
    let espacos = espacos.len();
    println!("A string tinha {espacos} espaços.");

    // Com `mut`, o tipo é fixo:
    let mut numero = 10;
    println!("numero antes: {numero}");
    numero = 20; // ok
    // numero = "vinte"; // ERRO: expected integer, found &str
    println!("numero = {numero}");
}
