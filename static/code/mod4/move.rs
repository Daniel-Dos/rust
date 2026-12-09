// Atribuir um valor que não é Copy move a posse para a nova variável.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    nome: String,
    preco: f64,
}

fn main() {
    let p1 = Produto {
        nome: String::from("Teclado"),
        preco: 120.0,
    };

    // p1 é movido para p2: a partir daqui, p1 não existe mais.
    let p2 = p1;

    // Se você descomentar a linha abaixo, o compilador acusa E0382.
    // println!("{p1:?}");

    println!("p2 = {p2:?}");

    // Passar para uma função sem referência também move.
    consumir(p2);

    // Se você descomentar a linha abaixo, o compilador acusa E0382.
    // println!("{p2:?}");
}

fn consumir(produto: Produto) {
    println!("consumido: {produto:?}");
}
