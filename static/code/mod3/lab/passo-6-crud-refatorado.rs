// Passo 6: CRUD refatorado em funções e métodos.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    // TODO 1: implemente o construtor padrão.
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        let _ = (id, nome, preco);
        todo!()
    }

    // TODO 2: devolva "#id nome | R$ preço" formatado.
    fn descricao(&self) -> String {
        todo!()
    }
}

// TODO 3: implemente a listagem.
fn listar(produtos: &Vec<Produto>) {
    let _ = produtos;
}

// TODO 4: devolva o produto com o id informado.
fn buscar(produtos: &Vec<Produto>, id: u32) -> Option<&Produto> {
    let _ = (produtos, id);
    None
}

// TODO 5: devolva uma referência mutável para atualizar o preço.
fn buscar_mut(produtos: &mut Vec<Produto>, id: u32) -> Option<&mut Produto> {
    let _ = (produtos, id);
    None
}

// TODO 6: remova o produto e devolva `true` se ele existia.
fn remover(produtos: &mut Vec<Produto>, id: u32) -> bool {
    let _ = (produtos, id);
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
