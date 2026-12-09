// Passo 3: trait Repositorio com métodos default e impl condicional.

#![allow(dead_code)]

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

trait Identificavel {
    fn id(&self) -> u32;
}

impl Identificavel for Produto {
    fn id(&self) -> u32 {
        self.id
    }
}

trait Resumo {
    fn resumo(&self) -> String;
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("#{} {}: R$ {:.2}", self.id, self.nome, self.preco)
    }
}

struct RepositorioMemoria<T> {
    itens: Vec<T>,
}

impl<T: Identificavel> RepositorioMemoria<T> {
    fn new() -> Self {
        Self { itens: Vec::new() }
    }

    fn adicionar(&mut self, item: T) {
        self.itens.push(item);
    }

    fn remover(&mut self, id: u32) -> Option<T> {
        let posicao = self.itens.iter().position(|item| item.id() == id)?;
        Some(self.itens.remove(posicao))
    }
}

trait Repositorio {
    type Item: Identificavel;

    fn listar(&self) -> &[Self::Item];
    fn buscar(&self, id: u32) -> Option<&Self::Item>;

    // TODO 1: implemente contar() como método default usando listar().
    fn contar(&self) -> usize {
        0
    }

    // TODO 2: implemente existe(id) como método default usando buscar().
    fn existe(&self, _id: u32) -> bool {
        false
    }
}

impl<T: Identificavel> Repositorio for RepositorioMemoria<T> {
    type Item = T;

    fn listar(&self) -> &[Self::Item] {
        &self.itens
    }

    fn buscar(&self, id: u32) -> Option<&Self::Item> {
        self.itens.iter().find(|item| item.id() == id)
    }
}

// TODO 3: troque o bound por T: Identificavel + Resumo e devolva os resumos.
impl<T: Identificavel> RepositorioMemoria<T> {
    fn resumos(&self) -> Vec<String> {
        Vec::new()
    }
}

fn main() {
    let mut repo = RepositorioMemoria::new();
    repo.adicionar(Produto {
        id: 1,
        nome: String::from("Teclado"),
        preco: 199.90,
    });
    repo.adicionar(Produto {
        id: 2,
        nome: String::from("Mouse"),
        preco: 89.90,
    });

    println!("contar = {}", repo.contar());
    println!("existe 2? {}", repo.existe(2));
    println!("resumos: {:?}", repo.resumos());
    println!("removido: {:?}", repo.remover(1).map(|p| p.nome));
}
