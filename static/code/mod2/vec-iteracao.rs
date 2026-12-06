// As três formas de percorrer um vetor.
// Cada uma muda o que acontece com a posse do vetor.

fn main() {
    let mut precos = vec![10.0, 20.0, 30.0];

    // 1. `&precos`: apenas empresta para leitura.
    //    O vetor continua utilizável depois do laço.
    for preco in &precos {
        println!("Preço: {preco}");
    }

    // 2. `&mut precos`: empresta com permissão de alteração.
    //    O `*` acessa o valor por trás da referência.
    for preco in &mut precos {
        *preco *= 1.1;
    }
    println!("Com aumento: {precos:?}");

    // 3. `precos` (sem `&`): o vetor é movido para o laço.
    //    Este é o último uso possível dele.
    for preco in precos {
        println!("Último uso: {preco}");
    }

    // Descomente para ver o erro:
    // println!("{precos:?}"); // borrow of moved value: `precos`
}
