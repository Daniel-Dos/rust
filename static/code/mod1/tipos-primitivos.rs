// Tipos primitivos do Rust.

fn main() {
    // Inteiros com sinal (i) e sem sinal (u), com o número de bits no nome.
    let pequeno: i8 = -128; // de -128 a 127
    let medio: i32 = 42; // padrão para inteiros
    let grande: i64 = 9_000_000_000;
    let sem_sinal: u8 = 255; // de 0 a 255
    let tamanho_da_palavra: usize = 64; // usado em índices e tamanhos

    // Ponto flutuante: f32 e f64 (padrão).
    let pi: f64 = 3.14159;
    let temperatura: f32 = 23.5;

    // Booleano.
    let rust_e_legal: bool = true;

    // Caractere Unicode (4 bytes), com aspas simples.
    let letra: char = 'R';
    let emoji: char = '🦀';

    println!("i8: {pequeno}");
    println!("i32: {medio}");
    println!("i64: {grande}");
    println!("u8: {sem_sinal}");
    println!("usize: {tamanho_da_palavra}");
    println!("f64: {pi}");
    println!("f32: {temperatura}");
    println!("bool: {rust_e_legal}");
    println!("char: {letra} {emoji}");

    // Strings: `&str` é um empréstimo de texto; `String` é dona do conteúdo.
    let texto_fixo: &str = "Olá";
    let texto_editavel: String = String::from("Rust");
    println!("{texto_fixo}, {texto_editavel}!");
}
