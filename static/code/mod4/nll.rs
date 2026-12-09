// NLL: o empréstimo termina no último uso, não no fim do bloco.

fn main() {
    let mut dados = vec![1, 2, 3];

    let primeiro = &dados[0];
    println!("primeiro = {primeiro}");

    // Último uso de `primeiro` foi acima. O empréstimo imutável acabou,
    // então agora é permitido emprestar `dados` como mutável.
    dados.push(4);
    println!("dados = {dados:?}");
}
