// Newtype para o id e construtor que valida.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProdutoId(u32);

#[derive(Debug)]
struct Produto {
    id: ProdutoId,
    nome: String,
    preco: f64,
}

impl Produto {
    // Valida e devolve `Option`: `None` quando os dados não servem.
    fn new(id: u32, nome: &str, preco: f64) -> Option<Self> {
        if nome.trim().is_empty() || preco < 0.0 {
            return None;
        }
        Some(Self {
            id: ProdutoId(id),
            nome: nome.to_string(),
            preco,
        })
    }

    fn resumo(&self) -> String {
        format!("#{} {} por R$ {:.2}", self.id.0, self.nome, self.preco)
    }
}

fn main() {
    let valido = Produto::new(1, "Teclado", 199.90);
    match valido {
        Some(produto) => println!("Criado: {}", produto.resumo()),
        None => println!("Dados inválidos"),
    }

    let invalido = Produto::new(2, "  ", 10.0);
    match invalido {
        Some(produto) => println!("Criado: {:?}", produto),
        None => println!("Dados inválidos"),
    }

    // O newtype impede passar um `u32` qualquer onde se espera um id.
    let id = ProdutoId(7);
    println!("Id: {:?}", id);
}
