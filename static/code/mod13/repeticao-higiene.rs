// Repetição: `$( ... ),*` repete o trecho para cada argumento casado.
macro_rules! catalogo {
    ($( $sku:expr => $quantidade:expr ),* $(,)?) => {
        vec![ $( ($sku, $quantidade) ),* ]
    };
}

macro_rules! soma {
    ($( $valor:expr ),* $(,)?) => {{
        let mut total = 0;
        $( total += $valor; )*
        total
    }};
}

// Higiene: o `valor` criado aqui é outro, invisível para quem chama.
macro_rules! dobro {
    ($valor:expr) => {{
        let valor = $valor;
        valor * 2
    }};
}

fn main() {
    let itens = catalogo!("SKU-001" => 2, "SKU-002" => 1,);
    println!("catalogo: {itens:?}");
    println!("soma: {}", soma!(1, 2, 3));

    let valor = 7;
    println!("dobro: {}", dobro!(5));
    println!("valor do chamador: {valor}");
}
