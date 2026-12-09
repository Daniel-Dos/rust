// &[T] aceita Vec e array; &mut [T] permite alterar um trecho.

fn main() {
    let vendas = vec![120.0, 80.0, 200.0, 50.0];
    println!("total das vendas: {:.2}", total(&vendas));

    let amostra = [10.0, 2.5];
    println!("total da amostra: {:.2}", total(&amostra));

    let mut precos = [10, 20, 30, 40];
    dobrar(&mut precos[1..]);
    println!("precos = {precos:?}");
}

fn total(valores: &[f64]) -> f64 {
    valores.iter().sum()
}

fn dobrar(valores: &mut [i32]) {
    for valor in valores {
        *valor *= 2;
    }
}
