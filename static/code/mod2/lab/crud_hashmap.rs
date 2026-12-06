// Laboratório (versão B): CRUD com `HashMap<u32, Produto>`.
//
// A chave é o id do produto. Isso torna busca, atualização e remoção
// operações diretas, sem varrer a coleção.

use std::collections::HashMap;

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

    fn resumo(&self) -> String {
        format!("#{:02} {:<12} R$ {:>7.2}", self.id, self.nome, self.preco)
    }
}

fn main() {
    let mut produtos: HashMap<u32, Produto> = HashMap::new();

    // CREATE: a chave é o id, o valor é o produto.
    produtos.insert(1, Produto::new(1, "Teclado", 199.90));
    produtos.insert(2, Produto::new(2, "Mouse", 89.90));
    produtos.insert(3, Produto::new(3, "Monitor", 899.00));
    println!("== Catálogo ({} produtos)", produtos.len());

    // READ: listar todos. A ordem NÃO é garantida.
    for (id, produto) in &produtos {
        println!("{id}: {}", produto.resumo());
    }

    // READ: buscar por chave: acesso direto, sem varrer a coleção.
    let id_busca = 2;
    match produtos.get(&id_busca) {
        Some(produto) => println!("\nBusca #{}: {}", id_busca, produto.resumo()),
        None => println!("\nBusca #{id_busca}: não encontrado"),
    }

    // UPDATE: `get_mut` devolve `Option<&mut Produto>`.
    let id_update = 1;
    if let Some(produto) = produtos.get_mut(&id_update) {
        produto.preco = 179.90;
        println!("Preço de #{} atualizado", produto.id);
    }

    // CREATE condicional: `entry` só insere se a chave estiver livre.
    produtos
        .entry(4)
        .or_insert_with(|| Produto::new(4, "Webcam", 249.90));
    println!("\nCatálogo agora tem {} produtos", produtos.len());

    // DELETE: `remove` devolve o produto removido.
    let id_delete = 3;
    match produtos.remove(&id_delete) {
        Some(produto) => println!("Removido: {}", produto.nome),
        None => println!("Produto #{id_delete} não existe"),
    }

    // Resultado final.
    println!("\n== Catálogo final ({} produtos)", produtos.len());
    for produto in produtos.values() {
        println!("{}", produto.resumo());
    }
}
