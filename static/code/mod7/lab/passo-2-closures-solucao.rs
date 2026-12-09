// Passo 2 (solução): ordenar e filtrar com closures.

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
    let mut pedidos = pedidos();

    pedidos.sort_by(|a, b| b.valor.total_cmp(&a.valor));
    pedidos.retain(|pedido| pedido.status != Status::Cancelado);
    pedidos.sort_by(|a, b| a.cliente.cmp(&b.cliente));

    for pedido in &pedidos {
        println!("{}: {} ({:?})", pedido.cliente, pedido.valor, pedido.status);
    }
}
