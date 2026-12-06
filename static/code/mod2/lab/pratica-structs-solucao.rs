// Solução de referência da prática 4: structs.
//
// `media()` soma as notas com um `for` e trata a lista vazia antes de
// dividir. `situacao()` usa `if`/`else if` com a média já calculada.

#[derive(Debug)]
struct Aluno {
    nome: String,
    notas: Vec<f64>,
}

impl Aluno {
    fn new(nome: &str) -> Self {
        Self {
            nome: nome.to_string(),
            notas: Vec::new(),
        }
    }

    fn adicionar_nota(&mut self, nota: f64) {
        self.notas.push(nota);
    }

    fn media(&self) -> f64 {
        if self.notas.is_empty() {
            return 0.0;
        }
        let mut soma = 0.0;
        for nota in &self.notas {
            soma += nota;
        }
        soma / self.notas.len() as f64
    }

    fn situacao(&self) -> &str {
        let media = self.media();
        if media >= 7.0 {
            "aprovado"
        } else if media >= 5.0 {
            "recuperação"
        } else {
            "reprovado"
        }
    }
}

fn main() {
    let mut ana = Aluno::new("Ana");
    ana.adicionar_nota(8.0);
    ana.adicionar_nota(9.5);

    let mut bia = Aluno::new("Bia");
    bia.adicionar_nota(6.0);
    bia.adicionar_nota(5.5);
    bia.adicionar_nota(4.0);

    for aluno in [&ana, &bia] {
        println!(
            "{}: média {:.2} | {}",
            aluno.nome,
            aluno.media(),
            aluno.situacao()
        );
    }
}
