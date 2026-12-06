// Prática 4: structs, aluno com notas.
//
// Tarefas:
//   1. implemente `media()`: some as notas com um `for`;
//   2. devolva `0.0` se não houver notas (evite dividir por zero);
//   3. implemente `situacao()` com `if`/`else if`;
//   4. crie dois alunos, adicione notas e imprima o resultado.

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
        // TODO 1 e 2: calcule a média e trate a lista vazia.
        0.0
    }

    fn situacao(&self) -> &str {
        // TODO 3: "aprovado" (>= 7.0), "recuperação" (>= 5.0), "reprovado".
        "a definir"
    }
}

fn main() {
    let mut ana = Aluno::new("Ana");
    ana.adicionar_nota(8.0);
    ana.adicionar_nota(9.5);

    // TODO 4: crie outro aluno e imprima nome, média e situação.
    println!(
        "{}: média {:.2} | {}",
        ana.nome,
        ana.media(),
        ana.situacao()
    );
}
