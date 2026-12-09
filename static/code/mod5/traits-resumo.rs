// Um trait define um contrato; cada tipo decide como cumpri-lo.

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
    let produto = Produto {
        nome: String::from("Teclado"),
        preco: 199.90,
    };
    let curso = Curso {
        titulo: String::from("Rust básico"),
        aulas: 42,
    };

    println!("{}", produto.resumo());
    println!("{}", curso.resumo());
}
