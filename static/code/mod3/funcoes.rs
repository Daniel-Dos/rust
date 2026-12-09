// Funções agrupam passos e devolvem um valor.

fn main() {
    // `main` pode chamar funções declaradas depois dela.
    let total = soma(3, 4);
    println!("3 + 4 = {total}");

    let dobro = dobro(21);
    println!("Dobro de 21 = {dobro}");

    saudar("Ana");
}

// Parâmetros sempre têm tipo; o retorno vem depois de `->`.
fn soma(a: i32, b: i32) -> i32 {
    a + b // última expressão, sem ponto e vírgula: este é o valor de retorno
}

fn dobro(numero: i32) -> i32 {
    numero * 2
}

// Sem `->`, a função devolve `()` (unit). `saudar` é assim.
fn saudar(nome: &str) {
    println!("Olá, {nome}!");
}
