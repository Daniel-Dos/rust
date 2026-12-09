// Passo 5 (solução): a mesma operação com dispatch estático e dinâmico.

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
}

trait Repositorio {
    type Item: Identificavel;

    fn listar(&self) -> &[Self::Item];
    fn buscar(&self, id: u32) -> Option<&Self::Item>;

    fn contar(&self) -> usize {
        self.listar().len()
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

// Dispatch estático: o compilador gera uma versão por tipo concreto.
fn imprimir_generico<R: Repositorio<Item = Produto>>(repo: &R) {
    for produto in repo.listar() {
        println!("  {}", produto.nome);
    }
}

// Dispatch dinâmico: uma única versão consulta a vtable.
fn primeiro_nome(repo: &dyn Repositorio<Item = Produto>) -> Option<String> {
    repo.listar().first().map(|produto| produto.nome.clone())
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

    imprimir_generico(&repo);
    println!("primeiro: {:?}", primeiro_nome(&repo));
}
