// Laços: `loop`, `while` e `for`.

fn main() {
    // 1. `loop` repete até encontrar um `break`.
    // O valor depois de `break` se torna o resultado do laço.
    let mut tentativas = 0;
    let senha = loop {
        tentativas += 1;
        if tentativas == 3 {
            break "aberta";
        }
    };
    println!("Porta {senha} após {tentativas} tentativas");

    // 2. `while` repete enquanto a condição for verdadeira.
    let mut contagem = 3;
    while contagem > 0 {
        println!("Faltam {contagem}");
        contagem -= 1;
    }
    println!("Fim da contagem");

    // 3. `for` percorre um intervalo (`Range`), sem risco de laço infinito.
    let mut soma = 0;
    for numero in 1..=5 {
        // 1..=5 inclui o 5; 1..5 pararia no 4.
        soma += numero;
    }
    println!("Soma de 1 a 5: {soma}");

    // `for` também percorre coleções. O `&` empresta o vetor,
    // então ele continua utilizável depois do laço.
    let frutas = vec!["manga", "uva", "caju"];
    for fruta in &frutas {
        println!("Fruta: {fruta}");
    }
    println!("Total de frutas: {}", frutas.len());

    // 4. `break` e `continue` com rótulo.
    // O rótulo 'externo permite sair do laço de fora, não só do de dentro.
    'externo: for linha in 1..=3 {
        for coluna in 1..=3 {
            if linha == 2 && coluna == 2 {
                println!("Par ({linha}, {coluna}) encontrado; encerrando");
                break 'externo;
            }
            if coluna == 3 {
                continue 'externo; // pula para a próxima linha
            }
            println!("({linha}, {coluna})");
        }
    }
}
