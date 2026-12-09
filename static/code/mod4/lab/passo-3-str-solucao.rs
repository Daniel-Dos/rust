// Passo 3 (solução): aceitar &str no lugar de String na API.

#[derive(Debug)]
#[allow(dead_code)]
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
}

fn buscar_por_nome<'p>(produtos: &'p [Produto], termo: &str) -> Vec<&'p Produto> {
    let termo = termo.to_lowercase();
    produtos
        .iter()
        .filter(|produto| produto.nome.to_lowercase().contains(&termo))
        .collect()
}

fn main() {
    let produtos = vec![
        Produto::new(1, "Teclado", 199.90),
        Produto::new(2, "Mouse", 89.90),
        Produto::new(3, "Mousepad", 49.90),
    ];

    for produto in buscar_por_nome(&produtos, "mouse") {
        println!("#{} {}", produto.id, produto.nome);
    }
}
