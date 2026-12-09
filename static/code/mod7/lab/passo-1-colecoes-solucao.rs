// Passo 1 (solução): contar pedidos por status com HashMap.

#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    let mut contagem: HashMap<Status, u32> = HashMap::new();

    for pedido in &pedidos {
        *contagem.entry(pedido.status).or_insert(0) += 1;
    }

    // Ordena só para a saída ficar estável; os dados continuam em HashMap.
    let mut itens: Vec<(Status, u32)> = contagem.into_iter().collect();
    itens.sort_by_key(|(status, _)| *status as u8);

    for (status, quantidade) in itens {
        println!("{status:?}: {quantidade}");
    }
}
