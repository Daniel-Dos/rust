// Passo 6 (solução): CRUD refatorado em funções e métodos.

#[derive(Debug)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        Self {
            id,
            nome: nome.to_string(),
            preco,
        }
    }

    fn descricao(&self) -> String {
        format!("#{} {} | R$ {:.2}", self.id, self.nome, self.preco)
    }
}

fn listar(produtos: &Vec<Produto>) {
    for produto in produtos {
        println!("{}", produto.descricao());
    }
}

fn buscar(produtos: &Vec<Produto>, id: u32) -> Option<&Produto> {
    for produto in produtos {
        if produto.id == id {
            return Some(produto);
        }
    }
    None
}

fn buscar_mut(produtos: &mut Vec<Produto>, id: u32) -> Option<&mut Produto> {
    for produto in produtos.iter_mut() {
        if produto.id == id {
            return Some(produto);
        }
    }
    None
}

fn remover(produtos: &mut Vec<Produto>, id: u32) -> bool {
    for indice in 0..produtos.len() {
        if produtos[indice].id == id {
            produtos.remove(indice);
            return true;
        }
    }
    false
}

fn main() {
    let mut produtos: Vec<Produto> = Vec::new();
    produtos.push(Produto::new(1, "Teclado", 199.90));
    produtos.push(Produto::new(2, "Mouse", 89.90));

    listar(&produtos);

    if let Some(produto) = buscar(&produtos, 2) {
        println!("Busca: {}", produto.descricao());
    }

    if let Some(produto) = buscar_mut(&mut produtos, 1) {
        produto.preco = 179.90;
    }

    println!("Removido: {}", remover(&mut produtos, 2));
    listar(&produtos);
}
