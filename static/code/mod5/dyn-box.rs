// Box<dyn Trait> permite uma coleção com tipos concretos diferentes.

trait Resumo {
    fn resumo(&self) -> String;
}

struct Produto {
    nome: String,
    preco: f64,
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("{} por R$ {:.2}", self.nome, self.preco)
    }
}

struct Curso {
    titulo: String,
    aulas: u32,
}

impl Resumo for Curso {
    fn resumo(&self) -> String {
        format!("{} ({} aulas)", self.titulo, self.aulas)
    }
}

fn main() {
    // Cada elemento é um trait object: ponteiro para os dados e para a vtable.
    let itens: Vec<Box<dyn Resumo>> = vec![
        Box::new(Produto {
            nome: String::from("Teclado"),
            preco: 199.90,
        }),
        Box::new(Curso {
            titulo: String::from("Rust básico"),
            aulas: 42,
        }),
    ];

    for item in &itens {
        println!("{}", item.resumo());
    }
}
