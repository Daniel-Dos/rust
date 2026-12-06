// Prática 2: vetores, lista de compras.
//
// Tarefas:
//   1. adicione "feijão" com `push`;
//   2. remova o último item com `pop` e mostre o que saiu;
//   3. consulte o índice 10 com `.get(10)` sem quebrar o programa;
//   4. percorra a lista com `for item in &compras`;
//   5. aplique 10% de aumento nos preços usando `&mut`.

fn main() {
    let mut compras: Vec<String> = vec![
        String::from("leite"),
        String::from("café"),
        String::from("pão"),
    ];
    compras.push(String::from("arroz"));

    // TODO 1: adicione "feijão".

    // TODO 2: remova o último item e imprima com `{:?}`.

    // TODO 3: consulte o índice 10 e imprima o resultado.

    // TODO 4: percorra a lista emprestando (`&compras`).
    println!("Compras: {compras:?}");

    let mut precos = vec![10.0, 20.0, 30.0];
    precos.push(40.0);
    // TODO 5: percorra `&mut precos` e multiplique cada item por 1.1.
    println!("Preços: {precos:?}");
}
