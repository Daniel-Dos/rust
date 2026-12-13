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
    let (sku, nome, preco_centavos) = ("", " Camiseta ", 4990);

    let sku = obrigatorio!("sku", sku);
    let nome = obrigatorio!("nome", nome);

    match (sku, nome) {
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
        (sku, nome) => {
            for erro in [sku, nome].into_iter().filter_map(Result::err) {
                println!("erro: {erro}");
            }
        }
    }
}
