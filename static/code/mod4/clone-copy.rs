// Copy copia de graça; Clone copia o heap, e o custo é explícito.

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Produto {
    nome: String,
    preco: f64,
}

fn main() {
    // i32 implementa Copy: a atribuição copia o valor.
    let a = 10;
    let b = a;
    println!("a = {a}, b = {b}");

    // String não implementa Copy: aqui seria um move.
    let original = Produto {
        nome: String::from("Mouse"),
        preco: 89.9,
    };

    // clone deixa a cópia explícita, inclusive do texto no heap.
    let copia = original.clone();
    println!("original = {original:?}");
    println!("copia = {copia:?}");
}
