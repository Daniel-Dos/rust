// Retorno implícito, `return` antecipado e tupla.

fn main() {
    println!("Número e é par: {:?}", par_ou_impar(7));
    println!("Nota: {}", conceito(9.5));
    println!("Divisão: {:?}", divide(10, 2));
    println!("Divisão por zero: {:?}", divide(10, 0));
}

// Devolve uma tupla com dois valores de tipos diferentes.
fn par_ou_impar(numero: i32) -> (i32, bool) {
    if numero % 2 == 0 {
        (numero, true)
    } else {
        (numero, false)
    }
}

// `return` antecipado sai antes do fim da função.
fn conceito(nota: f64) -> char {
    if nota >= 9.0 {
        return 'A';
    }
    'B'
}

// A tupla carrega o resultado e se houve sucesso.
fn divide(a: i32, b: i32) -> (i32, bool) {
    if b == 0 {
        return (0, false);
    }
    (a / b, true)
}
