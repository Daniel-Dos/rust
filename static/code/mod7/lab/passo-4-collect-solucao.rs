// Passo 4 (solução): coletar em Vec, HashMap e Result.

#![allow(dead_code)]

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

    let nomes: Vec<&str> = pedidos
        .iter()
        .filter(|pedido| pedido.status == Status::Pago)
        .map(|pedido| pedido.cliente.as_str())
        .collect();

    let por_id: HashMap<u32, &str> = pedidos
        .iter()
        .map(|pedido| (pedido.id, pedido.cliente.as_str()))
        .collect();

    let textos = ["19.90", "abc", "450.00"];
    let valores: Result<Vec<f64>, _> = textos.iter().map(|texto| texto.parse::<f64>()).collect();

    println!("nomes: {nomes:?}");
    println!("por id: {por_id:?}");
    println!("valores: {valores:?}");
}
