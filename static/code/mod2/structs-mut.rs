// `mut` na variável libera a alteração da instância inteira.

#[derive(Debug)]
struct Produto {
    nome: String,
    preco: f64,
}

fn main() {
    // Sem `mut`: a instância é somente leitura.
    let fixo = Produto {
        nome: String::from("Monitor"),
        preco: 899.00,
    };
    println!("{} custa {:.2}", fixo.nome, fixo.preco);

    // Descomente para ver o erro:
    // fixo.preco = 849.00; // cannot assign to `fixo.preco`

    // Com `mut`: qualquer campo pode ser alterado.
    let mut produto = Produto {
        nome: String::from("Mouse"),
        preco: 89.90,
    };

    produto.preco = 79.90;
    produto.nome = String::from("Mouse sem fio");
    println!("{produto:?}");
}
