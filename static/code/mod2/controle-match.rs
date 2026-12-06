// `match` compara um valor com uma lista de padrões.
//
// Aqui usamos apenas padrões simples, para comparar com `else if`.
// Na aula 5 (enums e `Option`) o `match` mostra todo o seu poder.

fn main() {
    let codigo = 404;

    // Cada braço é um padrão, seguido de `=>` e do resultado.
    // `|` combina padrões e `_` é o curinga ("qualquer outro valor").
    let mensagem = match codigo {
        200 => "OK",
        301 | 302 => "Redirecionamento",
        404 => "Não encontrado",
        500 => "Erro interno",
        _ => "Código desconhecido",
    };
    println!("{codigo}: {mensagem}");

    // Faixas também são padrões válidos.
    let idade = 15;
    let faixa = match idade {
        0..=12 => "criança",
        13..=17 => "adolescente",
        18..=59 => "adulto",
        _ => "idoso",
    };
    println!("Faixa: {faixa}");

    // O `match` é exaustivo: sem o `_` (ou sem cobrir todos os casos),
    // o compilador recusa o código.
    // let incompleto = match codigo {
    //     200 => "OK",
    // };
}
