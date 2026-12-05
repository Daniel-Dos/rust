// Laboratório — passo 2: variáveis, mutabilidade e constantes.

const LIMITE: u32 = 100;

fn main() {
    let curso = "Rust";
    println!("Estudando {curso}");

    // 1. Descomente a linha abaixo e observe o erro do compilador.
    // curso = "Go";

    let mut tentativas = 0;
    tentativas += 1;
    tentativas += 1;
    println!("Tentativas: {tentativas}");

    let mut pontos = 90;
    pontos += 15;
    println!("Pontos: {pontos} (limite: {LIMITE})");
    println!("Passou do limite? {}", pontos > LIMITE);

    // 2. Crie uma constante com o nome do curso e imprima-a.
}
