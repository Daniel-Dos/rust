// Statements executam uma ação; expressões produzem um valor.

fn main() {
    // Um bloco também é expressão: devolve o valor da última linha.
    let area = {
        let largura = 4;
        let altura = 3;
        largura * altura // sem `;`: este é o valor do bloco
    };
    println!("Área: {area}");

    // Aritmética é expressão.
    let soma = 10 + 5;
    println!("Soma: {soma}");

    // `let` é statement: não devolve valor e não pode ser atribuído.
    // let copia = let outra = 1; // erro: espera uma expressão

    // Com `;` no fim, o bloco deixa de devolver o número e devolve `()`.
    let nada = {
        let _ = 2 + 2; // o último item do bloco é um `let`, que não devolve valor
    };
    println!("Nada é unit: {nada:?}");
}
