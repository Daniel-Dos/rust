// Solução de referência da prática 1: FizzBuzz.
//
// A ordem importa: testar `% 15` primeiro garante que 15, 30, 45...
// caiam em "FizzBuzz" em vez de "Fizz".

fn main() {
    for numero in 1..=20 {
        if numero % 15 == 0 {
            println!("FizzBuzz");
        } else if numero % 3 == 0 {
            println!("Fizz");
        } else if numero % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{numero}");
        }
    }
}
