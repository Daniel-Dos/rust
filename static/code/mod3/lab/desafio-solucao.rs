// Desafio (solução): categoria, newtype e validação no construtor.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProdutoId(u32);

#[derive(Debug)]
enum Categoria {
    Eletronico,
    Alimento,
    Vestuario,
}

#[derive(Debug)]
struct Produto {
    id: ProdutoId,
    nome: String,
    preco: f64,
    categoria: Categoria,
}

impl Produto {
    fn new(id: u32, nome: &str, preco: f64, categoria: Categoria) -> Option<Self> {
        // `@` testa a faixa e mantém o valor; `let ... else` sai cedo.
        let id @ 1..=999 = id else {
            return None;
        };

        let nome = nome.trim();
        if nome.is_empty() || preco < 0.0 {
            return None;
        }

        Some(Self {
            id: ProdutoId(id),
            nome: nome.to_string(),
            preco,
            categoria,
        })
    }

    fn descricao(&self) -> String {
        let categoria = match self.categoria {
            Categoria::Eletronico => "eletrônico",
            Categoria::Alimento => "alimento",
            Categoria::Vestuario => "vestuário",
        };
        format!(
            "#{} {} | R$ {:.2} | {categoria}",
            self.id.0, self.nome, self.preco
        )
    }
}

fn main() {
    let produtos = [
        Produto::new(1, "Teclado", 199.90, Categoria::Eletronico),
        Produto::new(0, "Inválido", 10.0, Categoria::Alimento),
        Produto::new(2, "Camiseta", 49.90, Categoria::Vestuario),
    ];

    for produto in &produtos {
        match produto {
            Some(produto) => println!("{}", produto.descricao()),
            None => println!("Produto recusado na validação"),
        }
    }
}
