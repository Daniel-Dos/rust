struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

mod dominio {
    #[macro_export]
    macro_rules! validar_campos {
        ($( $campo:literal => $valor:expr ),+ $(,)?) => {{
            let mut erros = Vec::new();
            $(
                if $valor.trim().is_empty() {
                    erros.push(format!("{}: campo obrigatorio", $campo));
                }
            )+
            erros
        }};
    }

    #[macro_export]
    macro_rules! validar_ou_erro {
        ($( $campo:literal => $valor:expr ),+ $(,)?) => {
            match $crate::validar_campos!($( $campo => $valor ),+) {
                erros if erros.is_empty() => Ok(()),
                erros => Err(erros.join("; ")),
            }
        };
    }
}

// A borda HTTP só traduz o domínio para status + corpo. O handler do axum
// chamaria esta função e devolveria o mesmo par (status, mensagem).
fn criar_produto(
    sku: String,
    nome: String,
    preco_centavos: i64,
) -> Result<Produto, (u16, String)> {
    validar_ou_erro!("sku" => &sku, "nome" => &nome).map_err(|erro| (400, erro))?;

    if !(1..=9_999_999).contains(&preco_centavos) {
        return Err((422, format!("preco fora da faixa: {preco_centavos}")));
    }

    Ok(Produto {
        sku,
        nome,
        preco_centavos,
    })
}

fn main() {
    let casos = [
        ("".to_owned(), "Camiseta".to_owned(), 4990),
        ("SKU-001".to_owned(), "Camiseta".to_owned(), 0),
        ("SKU-001".to_owned(), "Camiseta".to_owned(), 4990),
    ];

    for (sku, nome, preco) in casos {
        match criar_produto(sku, nome, preco) {
            Ok(produto) => println!(
                "201: {} / {} / {} centavos",
                produto.sku, produto.nome, produto.preco_centavos
            ),
            Err((status, erro)) => println!("{status}: {erro}"),
        }
    }
}
