// Laboratório — passo 3: shadowing.
//
// Tarefa: use shadowing para converter o texto em número e somar 1,
// sem criar nomes diferentes.

fn main() {
    let valor = "42";
    println!("Texto: {valor}");

    let valor: i32 = valor.parse().unwrap();
    println!("Número + 1: {}", valor + 1);
}
