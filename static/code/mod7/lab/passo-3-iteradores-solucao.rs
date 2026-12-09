// Passo 3 (solução): filtrar e transformar com iteradores.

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

    for cliente in pedidos
        .iter()
        .filter(|pedido| pedido.status == Status::Pago)
        .map(|pedido| pedido.cliente.as_str())
    {
        println!("pago: {cliente}");
    }

    for (indice, pedido) in pedidos.iter().enumerate() {
        println!("{indice}: {}", pedido.cliente);
    }
}
