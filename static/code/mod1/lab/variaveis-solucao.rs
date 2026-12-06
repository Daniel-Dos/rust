// Solução de referência do passo 2.
//
// `let` cria uma variável que pode ser lida, mas não alterada sem `mut`.
// `const` cria uma constante: o valor é fixo, o tipo é obrigatório e o
// nome costuma ser escrito em MAIÚSCULAS.

const LIMITE: u32 = 100;
const CURSO: &str = "Rust";

fn main() {
    let curso = "Rust";
    println!("Estudando {curso}");

    // 1. `curso = "Go";` sem `mut` falha com "cannot assign twice to
    // immutable variable". Para alterar, seria `let mut curso = "Rust";`.
    //
    // Descomente a linha abaixo para ver o erro do compilador.
    // curso = "Go";

    let mut tentativas = 0;
    tentativas += 1;
    tentativas += 1;
    println!("Tentativas: {tentativas}");

    let mut pontos = 90;
    pontos += 15;
    println!("Pontos: {pontos} (limite: {LIMITE})");
    println!("Passou do limite? {}", pontos > LIMITE);

    // 2. Constante criada no topo do arquivo e usada aqui.
    println!("Curso: {CURSO}");
}
