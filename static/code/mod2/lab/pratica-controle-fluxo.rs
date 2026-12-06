// Prática 1: FizzBuzz com `for` e `if`/`else if`.
//
// Tarefa: para cada número de 1 a 20, imprima:
//   "FizzBuzz" se for múltiplo de 3 e de 5;
//   "Fizz"     se for múltiplo de 3;
//   "Buzz"     se for múltiplo de 5;
//   o número   nos demais casos.

fn main() {
    for numero in 1..=20 {
        // TODO: substitua este `println!` pela classificação.
        // Dica: teste `numero % 15 == 0` antes de `numero % 3 == 0`.
        println!("{numero}");
    }
}
