// Um método default pode chamar um método obrigatório do mesmo trait.

trait Resumo {
    fn autor(&self) -> String;

    // Implementação padrão: usa autor(), que cada tipo precisa fornecer.
    fn resumo(&self) -> String {
        format!("(leia mais de {})", self.autor())
    }
}

struct Artigo {
    titulo: String,
    autor: String,
}

impl Resumo for Artigo {
    fn autor(&self) -> String {
        self.autor.clone()
    }

    // Sobrescreve o default quando o resultado precisa ser diferente.
    fn resumo(&self) -> String {
        format!("{} por {}", self.titulo, self.autor)
    }
}

struct Nota {
    autor: String,
}

impl Resumo for Nota {
    fn autor(&self) -> String {
        self.autor.clone()
    }
    // Sem resumo(): usa a implementação padrão do trait.
}

fn main() {
    let artigo = Artigo {
        titulo: String::from("Ownership na prática"),
        autor: String::from("Ana"),
    };
    let nota = Nota {
        autor: String::from("Bruno"),
    };

    println!("{}", artigo.resumo());
    println!("{}", nota.resumo());
}
