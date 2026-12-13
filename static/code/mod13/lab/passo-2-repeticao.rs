struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

macro_rules! obrigatorio {
    ($campo:literal, $valor:expr) => {
        if $valor.trim().is_empty() {
            Err(format!("{}: campo obrigatorio", $campo))
        } else {
            Ok($valor.trim().to_owned())
        }
    };
}

fn main() {
    let (sku, nome, preco_centavos) = ("", " ", 4990);

    // TODO: crie `validar_campos!` com repetição `$( ... ),+` que recebe pares
    // `"campo" => valor`, valida todos e devolve um `Vec<String>` com todos os
    // erros encontrados (não pare no primeiro, como este código faz).
    match (obrigatorio!("sku", sku), obrigatorio!("nome", nome)) {
        (Ok(sku), Ok(nome)) => {
            let produto = Produto {
                sku,
                nome,
                preco_centavos,
            };
            println!(
                "produto: {} / {} / {} centavos",
                produto.sku, produto.nome, produto.preco_centavos
            );
        }
        (Err(erro), _) | (_, Err(erro)) => println!("erro: {erro}"),
    }
}
