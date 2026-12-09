// BTreeSet mantém os valores únicos em ordem.

use std::collections::BTreeSet;

fn main() {
    let mut ranking: BTreeSet<u32> = BTreeSet::new();
    ranking.insert(30);
    ranking.insert(10);
    ranking.insert(20);
    ranking.insert(10);

    println!("ranking: {ranking:?}");
    println!("menor: {:?}", ranking.first());
    println!("maior: {:?}", ranking.last());
    println!("tem 20? {}", ranking.contains(&20));

    let outros = BTreeSet::from([20, 30, 40]);

    print!("interseção: ");
    for valor in ranking.intersection(&outros) {
        print!("{valor} ");
    }
    println!();

    print!("união: ");
    for valor in ranking.union(&outros) {
        print!("{valor} ");
    }
    println!();

    for posicao in ranking.range(15..=30) {
        println!("range: {posicao}");
    }
}
