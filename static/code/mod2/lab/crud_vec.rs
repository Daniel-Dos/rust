// Laboratório (versão A): CRUD com `Vec<Produto>`.
//
// Create, Read, Update e Delete em memória. As quatro operações rodam em
// sequência para você comparar com a versão B (HashMap).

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
    let mut produtos: Vec<Produto> = Vec::new();

    // CREATE: adicionar produtos ao fim do vetor.
    produtos.push(Produto::new(1, "Teclado", 199.90));
    produtos.push(Produto::new(2, "Mouse", 89.90));
    produtos.push(Produto::new(3, "Monitor", 899.00));
    println!("== Catálogo ({} produtos)", produtos.len());

    // READ: listar todos.
    for produto in &produtos {
        println!("{}", produto.resumo());
    }

    // READ: buscar por id. `.iter().find()` percorre o vetor e devolve
    // `Option<&Produto>`: `Some` se encontrar, `None` se não.
    // (Iteradores serão destrinchados no Módulo 07; por enquanto, leia como
    // "encontre o primeiro produto cujo id seja igual a id_busca".)
    let id_busca = 2;
    match produtos.iter().find(|produto| produto.id == id_busca) {
        Some(produto) => println!("\nBusca #{}: {}", id_busca, produto.resumo()),
        None => println!("\nBusca #{id_busca}: não encontrado"),
    }

    // UPDATE: alterar o preço de um produto.
    // `iter_mut()` permite modificar o item encontrado.
    let id_update = 1;
    match produtos.iter_mut().find(|produto| produto.id == id_update) {
        Some(produto) => {
            produto.preco = 179.90;
            println!("Preço de #{} atualizado", produto.id);
        }
        None => println!("Produto #{id_update} não existe"),
    }

    // DELETE: remover pelo id.
    // `retain` mantém apenas os itens que satisfazem a condição.
    let id_delete = 3;
    let antes = produtos.len();
    produtos.retain(|produto| produto.id != id_delete);
    println!("\nRemovidos: {}", antes - produtos.len());

    // Resultado final.
    println!("== Catálogo final ({} produtos)", produtos.len());
    for produto in &produtos {
        println!("{}", produto.resumo());
    }
}
