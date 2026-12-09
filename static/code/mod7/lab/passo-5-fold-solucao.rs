// Passo 5 (solução): total, partição e buscas.

#![allow(dead_code)]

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

    let total: f64 = pedidos.iter().map(|pedido| pedido.valor).sum();

    let total_pagos: f64 = pedidos
        .iter()
        .filter(|pedido| pedido.status == Status::Pago)
        .fold(0.0, |acc, pedido| acc + pedido.valor);

    let (pagos, restantes): (Vec<&Pedido>, Vec<&Pedido>) = pedidos
        .iter()
        .partition(|pedido| pedido.status == Status::Pago);

    let maior = pedidos
        .iter()
        .max_by(|a, b| a.valor.total_cmp(&b.valor));

    let posicao = pedidos.iter().position(|pedido| pedido.cliente == "Bruno");

    println!("total: {total:.2}");
    println!("pagos: {total_pagos:.2}");
    println!("pagos: {pagos:?}");
    println!("restantes: {restantes:?}");
    println!("maior: {maior:?}");
    println!("bruno está em: {posicao:?}");
}
