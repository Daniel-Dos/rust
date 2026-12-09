// Passo 2: ordenar e filtrar com closures.
#![allow(dead_code)]

#![allow(unused_mut)]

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
    let mut pedidos = pedidos();

    // TODO 1: ordene por valor decrescente com sort_by.
    // TODO 2: remova os cancelados com retain.
    // TODO 3: ordene por nome de cliente com sort_by.

    for pedido in &pedidos {
        println!("{}: {} ({:?})", pedido.cliente, pedido.valor, pedido.status);
    }
}
