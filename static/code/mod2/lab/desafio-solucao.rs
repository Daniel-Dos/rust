// Solução de referência do desafio final.
//
// Tente resolver antes de abrir este arquivo. Compare a sua versão com
// esta e observe as decisões: `match &self.status`, a checagem de saldo
// antes de subtrair e o status incluído no resumo.

use std::collections::HashMap;

#[derive(Debug)]
enum Status {
    Ativo,
    Inativo,
}

impl Status {
    fn descricao(&self) -> &str {
        match self {
            Status::Ativo => "ativo",
            Status::Inativo => "inativo",
        }
    }
}

#[derive(Debug)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
    estoque: u32,
    status: Status,
}

impl Produto {
    fn new(id: u32, nome: &str, preco: f64, estoque: u32) -> Self {
        Self {
            id,
            nome: nome.to_string(),
            preco,
            estoque,
            status: Status::Ativo,
        }
    }

    fn resumo(&self) -> String {
        format!(
            "#{:02} {:<12} R$ {:>7.2} | {:>3} un. | {}",
            self.id,
            self.nome,
            self.preco,
            self.estoque,
            self.status.descricao()
        )
    }

    fn disponivel(&self) -> bool {
        let ativo = match &self.status {
            Status::Ativo => true,
            Status::Inativo => false,
        };
        ativo && self.estoque > 0
    }

    fn vender(&mut self, quantidade: u32) -> bool {
        if quantidade > self.estoque {
            return false;
        }
        self.estoque -= quantidade;
        true
    }
}

fn main() {
    let mut produtos: HashMap<u32, Produto> = HashMap::new();
    produtos.insert(1, Produto::new(1, "Teclado", 199.90, 12));
    produtos.insert(2, Produto::new(2, "Mouse", 89.90, 0));
    produtos.insert(3, Produto::new(3, "Monitor", 899.00, 4));

    // Desativar o monitor.
    if let Some(monitor) = produtos.get_mut(&3) {
        monitor.status = Status::Inativo;
    }

    for produto in produtos.values() {
        println!("{}", produto.resumo());
        println!("   Disponível para venda? {}", produto.disponivel());
    }

    // Venda com estoque.
    if let Some(teclado) = produtos.get_mut(&1) {
        let vendido = teclado.vender(2);
        println!("\nVenda de 2 teclados: {vendido}");
        println!("{}", teclado.resumo());
    }

    // Venda sem estoque: devolve `false` e nada muda.
    if let Some(mouse) = produtos.get_mut(&2) {
        println!("Venda de 1 mouse: {}", mouse.vender(1));
        println!("{}", mouse.resumo());
    }
}
