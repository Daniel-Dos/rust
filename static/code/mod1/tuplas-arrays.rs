// Tuplas e arrays: duas formas de agrupar valores.
//
// - Tupla: tamanho fixo, tipos podem ser diferentes. Acesso por índice (`.0`).
// - Array: tamanho fixo, todos os elementos do mesmo tipo.

fn main() {
    // Tupla heterogênea.
    let pessoa = ("Ana", 28, true);
    println!("Nome: {}", pessoa.0);
    println!("Idade: {}", pessoa.1);
    println!("Ativa: {}", pessoa.2);

    // Desestruturação de tupla.
    let (nome, idade, ativa) = pessoa;
    println!("{nome} tem {idade} anos. Ativa? {ativa}");

    // Array homogêneo, com tamanho conhecido em tempo de compilação.
    let notas: [f64; 4] = [8.5, 7.0, 9.2, 6.8];
    println!("Notas: {notas:?}");
    println!("Primeira nota: {}", notas[0]);
    println!("Quantidade de notas: {}", notas.len());

    // O compilador impede acesso fora dos limites.
    // println!("{}", notas[10]); // ERRO em tempo de compilação

    // Iterando sobre o array.
    let mut soma = 0.0;
    for nota in notas {
        soma += nota;
    }
    let media = soma / notas.len() as f64;
    println!("Média: {media:.2}");
}
