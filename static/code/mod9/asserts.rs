// As macros de asserção também funcionam fora de testes.
// Aqui um `main` demonstra o que `assert!` e `assert_eq!` verificam.
fn dobro(n: i32) -> i32 {
    n * 2
}

fn main() {
    let resultado = dobro(21);

    // Falha o programa se a expressão for falsa.
    assert!(resultado > 0);

    // Mostra esquerda e direita se a igualdade falhar.
    assert_eq!(resultado, 42);
    assert_ne!(resultado, 0);

    println!("todas as verificações passaram: {resultado}");
}
