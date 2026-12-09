// move leva a posse para dentro da closure.

fn multiplicador(fator: i32) -> impl Fn(i32) -> i32 {
    move |valor| valor * fator
}

fn main() {
    let texto = String::from("Rust");
    let mostrar = move || println!("{texto}");
    mostrar();

    let vezes_tres = multiplicador(3);
    println!("3 x 7 = {}", vezes_tres(7));

    let mut total = 0;
    let mut somar = |valor: i32| total += valor;
    somar(2);
    somar(3);
    println!("total: {total}");
}
