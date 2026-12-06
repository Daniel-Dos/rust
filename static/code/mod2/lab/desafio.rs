// Desafio final: estoque e status no CRUD.
//
// O enunciado está nos TODOs. O programa compila desde o início, mas as
// respostas provisórias fazem a saída ficar incompleta até você implementar.

use std::collections::HashMap;

#[derive(Debug)]
#[allow(dead_code)] // `Inativo` só é usado quando você conclui o TODO 5.
enum Status {
    Ativo,
    Inativo,
}

impl Status {
    fn descricao(&self) -> &str {
        // TODO 1: use `match self` para devolver "ativo" ou "inativo".
        "?"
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
        // TODO 4: acrescente o status ao resumo com `self.status.descricao()`.
        format!(
            "#{:02} {:<12} R$ {:>7.2} | {:>3} un.",
            self.id, self.nome, self.preco, self.estoque
        )
    }

    fn disponivel(&self) -> bool {
        // TODO 2: só está disponível se o status for `Ativo` E o estoque
        // for maior que zero. Use `match &self.status`.
        false
    }

    // Retira unidades do estoque. Devolve `false` se não houver saldo.
    fn vender(&mut self, quantidade: u32) -> bool {
        // TODO 3: se `quantidade` for maior que o estoque, devolva `false`
        // sem alterar nada. Caso contrário, subtraia e devolva `true`.
        let _ = quantidade; // remova esta linha ao implementar
        false
    }
}

fn main() {
    let mut produtos: HashMap<u32, Produto> = HashMap::new();
    produtos.insert(1, Produto::new(1, "Teclado", 199.90, 12));
    produtos.insert(2, Produto::new(2, "Mouse", 89.90, 0));
    produtos.insert(3, Produto::new(3, "Monitor", 899.00, 4));

    // TODO 5: desative o monitor. Use `produtos.get_mut(&3)` para pegar
    // o produto e troque `status` para `Status::Inativo`.

    for produto in produtos.values() {
        println!("{}", produto.resumo());
        println!(
            "   status: {} | disponível: {}",
            produto.status.descricao(),
            produto.disponivel()
        );
    }

    // Venda com estoque.
    if let Some(teclado) = produtos.get_mut(&1) {
        println!("\nVenda de 2 teclados: {}", teclado.vender(2));
        println!("{}", teclado.resumo());
    }

    // TODO 6: tente vender 1 mouse (estoque zero) e confirme que a venda
    // devolve `false` e que o estoque não fica negativo.
}
