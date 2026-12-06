// Controle de fluxo com `if`, `else if` e `else`.
//
// Em Rust, `if` é uma expressão: além de executar um bloco, ele produz
// um valor que pode ser atribuído a uma variável.

fn main() {
    let idade = 20;

    // Forma de instrução: só executa um bloco.
    if idade >= 18 {
        println!("Maior de idade");
    } else {
        println!("Menor de idade");
    }

    // Forma de expressão: o resultado de cada braço vira o valor de `categoria`.
    let categoria = if idade >= 18 { "adulto" } else { "menor" };
    println!("Categoria: {categoria}");

    // `else if` encadeia condições, testadas de cima para baixo.
    let nota = 7.5;
    let conceito = if nota >= 9.0 {
        "A"
    } else if nota >= 7.0 {
        "B"
    } else if nota >= 5.0 {
        "C"
    } else {
        "D"
    };
    println!("Conceito: {conceito}");

    // Os dois braços precisam devolver o MESMO tipo.
    // Este código não compila:
    // let resultado = if idade >= 18 { 1 } else { "menor" };

    // A condição precisa ser `bool`. Não existe "valor verdadeiro" como em
    // JavaScript ou Python: números e textos não são convertidos sozinhos.
    let tem_convite = true;
    if tem_convite {
        println!("Pode entrar");
    }
}
