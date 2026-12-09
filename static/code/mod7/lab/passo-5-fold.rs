// Passo 5: total, partição e buscas.
#![allow(dead_code)]

#![allow(unused_variables)]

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

    // TODO 1: some todos os valores com sum.
    let total: f64 = 0.0;

    // TODO 2: some só os pagos com fold.
    let total_pagos: f64 = 0.0;

    // TODO 3: separe pagos e restantes com partition.
    let (pagos, restantes): (Vec<&Pedido>, Vec<&Pedido>) = (Vec::new(), Vec::new());

    // TODO 4: encontre o maior valor e a posição do Bruno.
    let maior: Option<&Pedido> = None;
    let posicao: Option<usize> = None;

    println!("total: {total:.2}");
    println!("pagos: {total_pagos:.2}");
    println!("pagos: {pagos:?}");
    println!("restantes: {restantes:?}");
    println!("maior: {maior:?}");
    println!("bruno está em: {posicao:?}");
}
