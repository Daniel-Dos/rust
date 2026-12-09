// impl Trait no retorno esconde o tipo concreto, mas devolve um só tipo.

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

#[allow(dead_code)]
struct Curso {
    titulo: String,
}

impl Resumo for Curso {
    fn resumo(&self) -> String {
        format!("curso {}", self.titulo)
    }
}

// O chamador sabe apenas que o retorno implementa Resumo.
fn criar_produto() -> impl Resumo {
    Produto {
        nome: String::from("Teclado"),
    }
}

// Isto não compila: o tipo concreto precisa ser o mesmo nos dois ramos.
// fn escolher(produto: bool) -> impl Resumo {
//     if produto {
//         Produto { nome: String::from("Mouse") }
//     } else {
//         Curso { titulo: String::from("Rust") }
//     }
// }

fn main() {
    let item = criar_produto();
    println!("{}", item.resumo());
}
