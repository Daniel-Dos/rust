// Trocar valores soltos por um enum de estados.

#[derive(Debug, Clone, PartialEq)]
enum Status {
    Ativo,
    Inativo,
}

#[derive(Debug, Clone, PartialEq)]
enum Categoria {
    Eletronico,
    Alimento,
    Vestuario,
}

#[derive(Debug)]
struct Produto {
    nome: String,
    preco: f64,
    status: Status,
    categoria: Categoria,
}

impl Produto {
    fn new(nome: &str, preco: f64, categoria: Categoria) -> Self {
        Self {
            nome: nome.to_string(),
            preco,
            status: Status::Ativo, // todo produto nasce ativo
            categoria,
        }
    }

    fn descricao(&self) -> String {
        // `match` exaustivo: uma variante nova quebra a compilação até ser tratada.
        let status = match self.status {
            Status::Ativo => "ativo",
            Status::Inativo => "inativo",
        };
        let categoria = match self.categoria {
            Categoria::Eletronico => "eletrônico",
            Categoria::Alimento => "alimento",
            Categoria::Vestuario => "vestuário",
        };
        format!(
            "{} ({categoria}), R$ {:.2}, {status}",
            self.nome, self.preco
        )
    }
}

fn main() {
    let mut produto = Produto::new("Teclado", 199.90, Categoria::Eletronico);
    println!("{}", produto.descricao());
    println!("Ativo? {}", produto.status == Status::Ativo);

    // Mudar de estado é atribuir outra variante, não um `bool`.
    produto.status = Status::Inativo;
    println!("{}", produto.descricao());

    // Todas as categorias são variantes válidas do mesmo tipo.
    let arroz = Produto::new("Arroz", 25.0, Categoria::Alimento);
    let camiseta = Produto::new("Camiseta", 49.90, Categoria::Vestuario);
    println!("{}", arroz.descricao());
    println!("{}", camiseta.descricao());
}
