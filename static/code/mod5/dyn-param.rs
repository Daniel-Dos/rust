// &dyn Trait evita a alocação quando o valor já existe em outro lugar.

trait Resumo {
    fn resumo(&self) -> String;
}

struct Produto {
    nome: String,
}

impl Resumo for Produto {
    fn resumo(&self) -> String {
        format!("produto {}", self.nome)
    }
}

struct Curso {
    titulo: String,
}

impl Resumo for Curso {
    fn resumo(&self) -> String {
        format!("curso {}", self.titulo)
    }
}

// A função aceita qualquer coisa que implemente Resumo, por referência.
fn imprimir_todos(itens: &[&dyn Resumo]) {
    for item in itens {
        println!("{}", item.resumo());
    }
}

fn main() {
    let produto = Produto {
        nome: String::from("Teclado"),
    };
    let curso = Curso {
        titulo: String::from("Rust básico"),
    };

    let itens: [&dyn Resumo; 2] = [&produto, &curso];
    imprimir_todos(&itens);
}
