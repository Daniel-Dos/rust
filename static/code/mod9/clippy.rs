// Exemplo de código que o clippy costuma apontar.
// Rode `cargo clippy -- -D warnings` no seu projeto.

pub fn soma_quadrados(valores: &[i32]) -> i32 {
    let mut soma = 0;

    // `needless_range_loop`: preferir iterar pelos itens.
    for i in 0..valores.len() {
        soma += valores[i] * valores[i];
    }

    soma
}

// Versão idiomática, sem o aviso:
pub fn soma_quadrados_idiomatica(valores: &[i32]) -> i32 {
    valores.iter().map(|v| v * v).sum()
}

fn main() {
    let valores = [1, 2, 3];
    assert_eq!(soma_quadrados(&valores), 14);
    assert_eq!(soma_quadrados_idiomatica(&valores), 14);
    println!("ok");
}
