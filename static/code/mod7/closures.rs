// Closures capturam o ambiente e podem ser passadas como função.

fn aplicar<F: Fn(i32) -> i32>(valor: i32, funcao: F) -> i32 {
    funcao(valor)
}

fn main() {
    let dobro = |n: i32| n * 2;
    println!("dobro: {}", aplicar(5, dobro));
    println!("mais um: {}", aplicar(5, |n| n + 1));

    let mut produtos: Vec<(&str, f64)> = vec![("Mouse", 89.90), ("Teclado", 199.90)];
    produtos.sort_by(|a, b| a.1.total_cmp(&b.1));
    println!("ordenados: {produtos:?}");

    let mut contador = 0;
    let mut incrementa = || contador += 1;
    incrementa();
    incrementa();
    println!("contador: {contador}");
}
