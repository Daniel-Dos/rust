// Uma struct em três partes: definição, instância e acesso aos campos.

// 1. A definição: um molde com nome e tipo de cada campo.
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn main() {
    // 2. A instância: cada campo recebe um valor.
    let teclado = Produto {
        id: 1,
        nome: String::from("Teclado"),
        preco: 199.90,
    };

    // 3. O acesso usa ponto, como em Java.
    println!("Produto #{}: {}", teclado.id, teclado.nome);
    println!("Preço: R$ {:.2}", teclado.preco);

    // A ordem dos campos pode variar; os nomes não.
    let mouse = Produto {
        nome: String::from("Mouse"),
        preco: 89.90,
        id: 2,
    };
    println!("{} custa R$ {:.2}", mouse.nome, mouse.preco);
}
