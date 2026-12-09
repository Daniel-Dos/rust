// Passo 2: guardar qualquer tipo identificável em um repositório genérico.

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

// TODO 1: restrinja T a Identificavel no impl.
impl<T> RepositorioMemoria<T> {
    fn new() -> Self {
        Self { itens: Vec::new() }
    }

    // TODO 2: implemente adicionar com push.
    fn adicionar(&mut self, item: T) {
        let _ = item;
    }

    fn listar(&self) -> &[T] {
        &self.itens
    }

    // TODO 3: encontre o item pelo id e devolva uma referência.
    fn buscar(&self, id: u32) -> Option<&T> {
        let _ = id;
        None
    }

    // TODO 4: remova o item pelo id e devolva o valor.
    fn remover(&mut self, id: u32) -> Option<T> {
        let _ = id;
        None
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
