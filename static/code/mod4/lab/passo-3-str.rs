// Passo 3: aceitar &str no lugar de String na API.

#[derive(Debug)]
#[allow(dead_code)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

impl Produto {
    fn new(id: u32, nome: &str, preco: f64) -> Self {
        // TODO 1: converta `nome` para String.
        let _ = nome;
        Self {
            id,
            nome: String::new(),
            preco,
        }
    }
}

// TODO 2: percorra `produtos`, compare o nome sem diferenciar maiúsculas e
// devolva as referências encontradas. Use `'p` para ligar retorno e catálogo.
fn buscar_por_nome<'p>(produtos: &'p [Produto], termo: &str) -> Vec<&'p Produto> {
    let _ = (produtos, termo);
    Vec::new()
}

fn main() {
    let produtos = vec![
        Produto::new(1, "Teclado", 199.90),
        Produto::new(2, "Mouse", 89.90),
        Produto::new(3, "Mousepad", 49.90),
    ];

    // TODO 3: chame `buscar_por_nome(&produtos, "mouse")` e imprima os nomes.
    for produto in buscar_por_nome(&produtos, "mouse") {
        println!("#{} {}", produto.id, produto.nome);
    }
}
