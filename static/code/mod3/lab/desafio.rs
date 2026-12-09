// Desafio: categoria, newtype e validação no construtor.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
struct ProdutoId(u32);

#[derive(Debug)]
enum Categoria {
    Eletronico,
    Alimento,
    Vestuario,
}

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: ProdutoId,
    nome: String,
    preco: f64,
    categoria: Categoria,
}

#[allow(dead_code)]
impl Produto {
    // TODO 1: use `let ... else` para recusar nome vazio e preço negativo.
    // TODO 2: use `@` para exigir que o id esteja em 1..=999.
    fn new(id: u32, nome: &str, preco: f64, categoria: Categoria) -> Option<Self> {
        let _ = (id, nome, preco, categoria);
        None
    }

    // TODO 3: inclua a categoria na descrição com `match`.
    fn descricao(&self) -> String {
        format!("#{} {}", self.id.0, self.nome)
    }
}

fn main() {
    let produtos = [
        Produto::new(1, "Teclado", 199.90, Categoria::Eletronico),
        Produto::new(0, "Inválido", 10.0, Categoria::Alimento),
        Produto::new(2, "Camiseta", 49.90, Categoria::Vestuario),
    ];

    for produto in &produtos {
        // TODO 4: trate `Some` e `None` com `match` ou `if let`.
        println!("{produto:?}");
    }
}
