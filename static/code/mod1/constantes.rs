// Constantes são avaliadas em tempo de compilação e não podem ser mutáveis.
// `const` é o mais comum; `static` define um valor com endereço fixo.

const LIMITE_MAXIMO: u32 = 100;
const NOME_DO_CURSO: &str = "Let's Rust";

// `static` é útil para valores globais. O acesso a `static mut` exige `unsafe`,
// por isso preferimos constantes sempre que possível.
static VERSAO: &str = "1.0.0";

fn main() {
    println!("Curso: {NOME_DO_CURSO}");
    println!("Versão: {VERSAO}");
    println!("Limite máximo: {LIMITE_MAXIMO}");

    let usado = 42;
    if usado > LIMITE_MAXIMO {
        println!("Passou do limite!");
    } else {
        println!("Dentro do limite. Restam {}", LIMITE_MAXIMO - usado);
    }
}
