// Operadores em Rust.

fn main() {
    let a = 10;
    let b = 3;

    // Aritméticos
    println!("Soma: {}", a + b);
    println!("Subtração: {}", a - b);
    println!("Multiplicação: {}", a * b);
    println!("Divisão inteira: {}", a / b);
    println!("Resto: {}", a % b);

    // Para obter divisão com casas decimais, use floats.
    let x = 10.0_f64;
    let y = 3.0_f64;
    println!("Divisão real: {:.2}", x / y);

    // Comparação (resultam em bool)
    println!("a == b: {}", a == b);
    println!("a > b: {}", a > b);
    println!("a != b: {}", a != b);

    // Lógicos
    let maior_de_idade = true;
    let tem_autorizacao = false;
    println!("Pode entrar: {}", maior_de_idade && tem_autorizacao);
    println!("Pode tentar: {}", maior_de_idade || tem_autorizacao);
    println!("Bloqueado: {}", !maior_de_idade);

    // Bitwise
    println!("a & b: {}", a & b);
    println!("a | b: {}", a | b);
    println!("a ^ b: {}", a ^ b);
    println!("a << 1: {}", a << 1);

    // Conversão explícita com `as`. Valores fora da faixa são truncados.
    let inteiro = 42_i32;
    let para_f64 = inteiro as f64;
    let para_u8 = inteiro as u8;
    println!("i32 -> f64: {para_f64}");
    println!("i32 -> u8: {para_u8}");

    let grande = 300_i32;
    let truncado = grande as u8; // 300 não cabe em u8: vira 44
    println!("300 como u8 (truncamento): {truncado}");
}
