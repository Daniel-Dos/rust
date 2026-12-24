fn soma_dos_quadrados(valores: &[u64]) -> u64 {
    valores.iter().map(|v| v * v).sum()
}

fn main() {
    let dados: Vec<u64> = (1..=1000).collect();
    // O otimizador pode calcular o resultado em compilacao ou remover o
    // calculo se o valor nao for usado. black_box impede os dois.
    let resultado =
        std::hint::black_box(soma_dos_quadrados(std::hint::black_box(&dados)));
    println!("soma dos quadrados = {resultado}");
}
