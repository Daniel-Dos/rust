// Solução de referência da prática 2: vetores.
//
// `.pop()` devolve `Option<T>`, `.get(10)` devolve `Option<&T>` e o laço
// com `&mut` permite alterar cada preço no lugar.

fn main() {
    let mut compras: Vec<String> = vec![
        String::from("leite"),
        String::from("café"),
        String::from("pão"),
    ];
    compras.push(String::from("arroz"));

    compras.push(String::from("feijão"));

    let removido = compras.pop();
    println!("Removido: {removido:?}");

    println!("Índice 10: {:?}", compras.get(10));

    for item in &compras {
        println!("Item: {item}");
    }
    println!("Compras: {compras:?}");

    let mut precos = vec![10.0, 20.0, 30.0];
    precos.push(40.0);
    for preco in &mut precos {
        *preco *= 1.1;
    }
    println!("Preços: {precos:?}");
}
