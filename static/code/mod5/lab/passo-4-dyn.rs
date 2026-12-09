// Passo 4: duas implementações e dispatch dinâmico com &dyn.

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

    fn existe(&self, id: u32) -> bool {
        self.buscar(id).is_some()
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

struct CatalogoSomenteLeitura {
    itens: Vec<Produto>,
}

impl CatalogoSomenteLeitura {
    fn new(itens: Vec<Produto>) -> Self {
        Self { itens }
    }
}

// TODO 1: implemente Repositorio para CatalogoSomenteLeitura (Item = Produto).
impl Repositorio for CatalogoSomenteLeitura {
    type Item = Produto;

    fn listar(&self) -> &[Produto] {
        &[]
    }

    fn buscar(&self, _id: u32) -> Option<&Produto> {
        None
    }
}

// TODO 2: troque o parâmetro genérico por &dyn Repositorio<Item = Produto>.
fn descrever<R: Repositorio<Item = Produto>>(repo: &R) -> String {
    format!("{} itens no repositório", repo.contar())
}

fn main() {
    let mut memoria = RepositorioMemoria::new();
    memoria.adicionar(Produto {
        id: 1,
        nome: String::from("Teclado"),
        preco: 199.90,
    });

    let somente_leitura = CatalogoSomenteLeitura::new(vec![Produto {
        id: 2,
        nome: String::from("Mouse"),
        preco: 89.90,
    }]);

    println!("{}", descrever(&memoria));
    println!("{}", descrever(&somente_leitura));
}
