// Uma função genérica serve para qualquer tipo que possa ser comparado.

fn maior<T: PartialOrd>(valores: &[T]) -> Option<&T> {
    if valores.is_empty() {
        return None;
    }

    let mut maior = &valores[0];
    for valor in valores {
        if valor > maior {
            maior = valor;
        }
    }

    Some(maior)
}

fn main() {
    let numeros = [3, 1, 4, 1, 5];
    println!("maior número: {:?}", maior(&numeros));

    let frutas = ["pera", "uva", "banana"];
    println!("maior fruta: {:?}", maior(&frutas));
}
