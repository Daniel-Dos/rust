// drop roda no fim do escopo, na ordem inversa da criação.

struct Recurso {
    nome: &'static str,
}

impl Drop for Recurso {
    fn drop(&mut self) {
        println!("liberando {}", self.nome);
    }
}

fn main() {
    let _a = Recurso { nome: "a" };

    {
        let _b = Recurso { nome: "b" };
        println!("fim do bloco interno");
    }

    let _c = Recurso { nome: "c" };
    println!("fim do main");
}
