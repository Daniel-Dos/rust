// Guards: uma condição extra dentro do braço do `match`.

fn main() {
    // O guard só deixa o braço casar se a condição também for verdadeira.
    for valor in [Some(4), Some(7), None] {
        match valor {
            Some(x) if x % 2 == 0 => println!("{x} é par"),
            Some(x) => println!("{x} é ímpar"),
            None => println!("sem valor"),
        }
    }

    // Sem guards, seria preciso aninhar um `if` dentro do braço.
    let numero = Some(5);
    match numero {
        Some(n) if n < 0 => println!("negativo: {n}"),
        Some(0) => println!("zero"),
        Some(n) => println!("positivo: {n}"),
        None => println!("nada"),
    }

    // Guards não contam para a exaustividade: o compilador ainda exige
    // um braço final que cubra tudo, por isso o `t =>` no fim.
    let temperatura = 30;
    match temperatura {
        t if t > 40 => println!("muito quente"),
        t if t > 25 => println!("quente"),
        t => println!("agradável ou frio: {t}"),
    }
}
