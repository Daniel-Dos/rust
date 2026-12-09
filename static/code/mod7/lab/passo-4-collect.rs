// Passo 4: coletar em Vec, HashMap e Result.
#![allow(dead_code)]

#![allow(unused_variables)]

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Pago,
    Pendente,
    Cancelado,
}

#[derive(Debug)]
struct Pedido {
    id: u32,
    cliente: String,
    valor: f64,
    status: Status,
}

fn pedidos() -> Vec<Pedido> {
    vec![
        Pedido {
            id: 1,
            cliente: String::from("Ana"),
            valor: 199.90,
            status: Status::Pago,
        },
        Pedido {
            id: 2,
            cliente: String::from("Bruno"),
            valor: 89.90,
            status: Status::Pendente,
        },
        Pedido {
            id: 3,
            cliente: String::from("Ana"),
            valor: 450.00,
            status: Status::Pago,
        },
        Pedido {
            id: 4,
            cliente: String::from("Carla"),
            valor: 30.00,
            status: Status::Cancelado,
        },
    ]
}

fn main() {
    let pedidos = pedidos();

    // TODO 1: colete os nomes dos pedidos pagos em Vec<&str>.
    let nomes: Vec<&str> = Vec::new();

    // TODO 2: colete id -> cliente em HashMap<u32, &str>.
    let por_id: HashMap<u32, &str> = HashMap::new();

    // TODO 3: colete os textos válidos em Result<Vec<f64>, _>.
    let textos = ["19.90", "abc", "450.00"];
    let valores: Result<Vec<f64>, std::num::ParseFloatError> = Ok(Vec::new());

    println!("nomes: {nomes:?}");
    println!("por id: {por_id:?}");
    println!("valores: {valores:?}");
}
