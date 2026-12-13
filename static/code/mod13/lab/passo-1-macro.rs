struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

fn obrigatorio(campo: &str, valor: &str) -> Result<String, String> {
    if valor.trim().is_empty() {
        Err(format!("{campo}: campo obrigatorio"))
    } else {
        Ok(valor.trim().to_owned())
    }
}

fn main() {
    let (sku, nome, preco_centavos) = ("", " Camiseta ", 4990);

    // TODO: troque a função `obrigatorio` por uma macro
    // `obrigatorio!("campo", valor)` que devolva o mesmo `Result` e continue
    // identificando o campo na mensagem de erro.
    let sku = obrigatorio("sku", sku);
    let nome = obrigatorio("nome", nome);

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
