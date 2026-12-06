// Mapas: `HashMap<K, V>` associa chaves a valores.
// A ordem de iteração NÃO é garantida.

use std::collections::HashMap;

fn main() {
    let mut estoque: HashMap<String, u32> = HashMap::new();

    // Inserir. Cada chave é dona do seu texto, por isso usamos `String`.
    estoque.insert(String::from("teclado"), 10);
    estoque.insert(String::from("mouse"), 25);
    estoque.insert(String::from("monitor"), 3);

    // Inserir de novo com a mesma chave substitui o valor
    // e devolve o anterior dentro de um `Option`.
    let anterior = estoque.insert(String::from("monitor"), 4);
    println!("Estoque anterior de monitor: {anterior:?}"); // Some(3)

    // Ler: `.get()` devolve `Option<&V>`.
    match estoque.get("mouse") {
        Some(quantidade) => println!("Mouse: {quantidade} unidades"),
        None => println!("Mouse não cadastrado"),
    }

    // `entry().or_insert()` insere um valor padrão se a chave não existir
    // e devolve uma referência mutável para o valor.
    let webcam = estoque.entry(String::from("webcam")).or_insert(0);
    *webcam += 1; // o `*` acessa o valor por trás da referência

    // Atualizar um valor que já existe.
    if let Some(quantidade) = estoque.get_mut("teclado") {
        *quantidade -= 1;
    }

    // Remover devolve o valor removido, se ele existia.
    let removido = estoque.remove("monitor");
    println!("Removido: {removido:?}"); // Some(4)

    // Iterar: cada item é uma tupla (&chave, &valor).
    // A ordem exibida pode mudar de uma execução para outra.
    for (produto, quantidade) in &estoque {
        println!("{produto}: {quantidade}");
    }

    // Contar ocorrências: o caso de uso clássico de `entry`.
    let frase = "rust é rápido e rust é seguro";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in frase.split_whitespace() {
        *contagem.entry(palavra).or_insert(0) += 1;
    }
    println!("Contagem: {contagem:?}");
}
