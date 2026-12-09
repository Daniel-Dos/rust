// `while let` repete enquanto o padrão casar.

fn main() {
    let mut fila = vec!["primeiro", "segundo", "terceiro"];

    // `pop` devolve `Some(item)` enquanto há itens e `None` quando esvazia.
    while let Some(item) = fila.pop() {
        println!("Processando: {item}");
    }

    println!("Fila vazia: {} itens", fila.len());
}
