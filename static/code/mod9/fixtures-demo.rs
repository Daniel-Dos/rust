// Builder de fixture + teste orientado a tabela, sem o harness de testes.
// Aqui usamos `assert_eq!` direto em um `main` para demonstrar a ideia.

#[derive(Debug)]
struct Pedido {
    cliente: String,
    total: f64,
    pago: bool,
}

// Builder simples: evita repetir todos os campos em cada caso.
struct PedidoBuilder {
    cliente: String,
    total: f64,
    pago: bool,
}

impl PedidoBuilder {
    fn novo() -> Self {
        PedidoBuilder {
            cliente: "Cliente".to_string(),
            total: 0.0,
            pago: false,
        }
    }

    fn cliente(mut self, nome: &str) -> Self {
        self.cliente = nome.to_string();
        self
    }

    fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }

    fn pago(mut self, pago: bool) -> Self {
        self.pago = pago;
        self
    }

    fn build(self) -> Pedido {
        Pedido {
            cliente: self.cliente,
            total: self.total,
            pago: self.pago,
        }
    }
}

fn total_pago(pedidos: &[Pedido]) -> f64 {
    pedidos
        .iter()
        .filter(|p| p.pago)
        .fold(0.0, |soma, p| soma + p.total)
}

fn main() {
    // Tabela de casos: entrada e saída esperada lado a lado.
    let casos = [
        (vec![], 0.0),
        (
            vec![
                PedidoBuilder::novo()
                    .cliente("Ana")
                    .total(10.0)
                    .pago(true)
                    .build(),
            ],
            10.0,
        ),
        (
            vec![
                PedidoBuilder::novo()
                    .cliente("Ana")
                    .total(10.0)
                    .pago(true)
                    .build(),
                PedidoBuilder::novo()
                    .cliente("Bruno")
                    .total(5.0)
                    .pago(false)
                    .build(),
                PedidoBuilder::novo()
                    .cliente("Carla")
                    .total(2.5)
                    .pago(true)
                    .build(),
            ],
            12.5,
        ),
    ];

    for (i, (pedidos, esperado)) in casos.iter().enumerate() {
        let obtido = total_pago(pedidos);
        let clientes: Vec<&str> = pedidos.iter().map(|p| p.cliente.as_str()).collect();
        assert_eq!(obtido, *esperado, "caso {i} falhou");
        println!("caso {i}: ok ({obtido}) clientes={clientes:?}");
    }
}
