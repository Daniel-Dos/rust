// Passo 4: `match` com guards, faixas e `|`.

#[derive(Debug)]
enum Status {
    Ativo,
    Inativo,
}

// TODO 1: classifique o preço:
//   até 50 (inclusive)   -> "barato"
//   até 200 (inclusive)  -> "médio"
//   acima de 200         -> "caro"
// Use guards, como `p if p <= 50.0`.
fn classificar(preco: f64) -> String {
    let _ = preco;
    String::from("?")
}

// TODO 2: use `match` exaustivo para descrever o status.
fn descrever(status: &Status) -> String {
    let _ = status;
    String::from("?")
}

fn main() {
    for preco in [30.0, 120.0, 900.0] {
        println!("R$ {preco:.2}: {}", classificar(preco));
    }
    println!("{}", descrever(&Status::Ativo));
    println!("{}", descrever(&Status::Inativo));
}
