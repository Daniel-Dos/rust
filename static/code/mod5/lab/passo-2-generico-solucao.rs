// Passo 2 (solução): guardar qualquer tipo identificável em um repositório genérico.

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

    fn listar(&self) -> &[T] {
        &self.itens
    }

    fn buscar(&self, id: u32) -> Option<&T> {
        self.itens.iter().find(|item| item.id() == id)
    }

    fn remover(&mut self, id: u32) -> Option<T> {
        match self.itens.iter().position(|item| item.id() == id) {
            Some(posicao) => Some(self.itens.remove(posicao)),
            None => None,
        }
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

    println!("itens: {}", repo.listar().len());
    println!("busca: {:?}", repo.buscar(2).map(|p| &p.nome));
    println!("removido: {:?}", repo.remover(1).map(|p| p.nome));
}
