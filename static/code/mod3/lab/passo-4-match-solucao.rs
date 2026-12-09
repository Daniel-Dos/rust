// Passo 4 (solução): `match` com guards, faixas e `|`.

#[derive(Debug)]
enum Status {
    Ativo,
    Inativo,
}

fn classificar(preco: f64) -> String {
    match preco {
        p if p <= 50.0 => String::from("barato"),
        p if p <= 200.0 => String::from("médio"),
        _ => String::from("caro"),
    }
}

fn descrever(status: &Status) -> String {
    match status {
        Status::Ativo => String::from("ativo"),
        Status::Inativo => String::from("inativo"),
    }
}

fn main() {
    for preco in [30.0, 120.0, 900.0] {
        println!("R$ {preco:.2}: {}", classificar(preco));
    }
    println!("{}", descrever(&Status::Ativo));
    println!("{}", descrever(&Status::Inativo));
}
