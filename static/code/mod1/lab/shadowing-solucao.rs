// Solução de referência do passo 3.
//
// `let valor: i32 = valor.parse().unwrap();` cria uma nova variável com o
// mesmo nome, agora do tipo `i32`. A partir daí, `valor` é o número, e a
// versão antiga (`&str`) deixa de existir para o código seguinte.

fn main() {
    let valor = "42";
    println!("Texto: {valor}");

    let valor: i32 = valor.parse().unwrap();
    println!("Número + 1: {}", valor + 1);
}
