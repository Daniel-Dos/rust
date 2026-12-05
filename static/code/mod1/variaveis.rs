// Variáveis em Rust são imutáveis por padrão.
// Use `mut` quando precisar alterar o valor.

fn main() {
    let nome = "Daniel"; // &str, imutável
    println!("Olá, {nome}!");

    // let idade = 30;
    // idade = 31; // ERRO: cannot assign twice to immutable variable

    let mut idade = 30; // com `mut`, podemos alterar
    println!("Idade inicial: {idade}");
    idade = 31;
    println!("Idade atualizada: {idade}");

    // O tipo pode ser inferido pelo compilador...
    let ano = 2026;
    // ...ou anotado explicitamente.
    let populacao: u64 = 8_100_000_000;

    println!("Ano: {ano} | População mundial: {populacao}");
}
