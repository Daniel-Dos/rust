// Desafio (solução): iterador que devolve apenas pedidos pagos.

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

struct PedidosPagos<'a> {
    pedidos: &'a [Pedido],
    indice: usize,
}

impl<'a> PedidosPagos<'a> {
    fn new(pedidos: &'a [Pedido]) -> Self {
        Self { pedidos, indice: 0 }
    }
}

impl<'a> Iterator for PedidosPagos<'a> {
    type Item = &'a Pedido;

    fn next(&mut self) -> Option<Self::Item> {
        while self.indice < self.pedidos.len() {
            let pedido: &'a Pedido = &self.pedidos[self.indice];
            self.indice += 1;

            if pedido.status == Status::Pago {
                return Some(pedido);
            }
        }

        None
    }
}

fn main() {
    let pedidos = pedidos();

    let total: f64 = PedidosPagos::new(&pedidos)
        .map(|pedido| pedido.valor)
        .sum();
    println!("total pago: {total:.2}");

    for pedido in PedidosPagos::new(&pedidos) {
        println!("#{} {}", pedido.id, pedido.cliente);
    }
}
