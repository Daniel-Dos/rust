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

fn main() {
    let (sku, nome, preco_centavos) = ("", " ", 4990);

    match validar_ou_erro!("sku" => sku, "nome" => nome) {
        Ok(()) => {
            let produto = Produto {
                sku: sku.trim().to_owned(),
                nome: nome.trim().to_owned(),
                preco_centavos,
            };
            println!(
                "produto: {} / {} / {} centavos",
                produto.sku, produto.nome, produto.preco_centavos
            );
        }
        Err(erro) => println!("400: {erro}"),
    }

    // TODO: escreva `criar_produto(sku, nome, preco_centavos)` que usa
    // `validar_ou_erro!` e devolve `Result<Produto, (u16, String)>`, mapeando
    // 400 para campo vazio e 422 para preço fora de 1..=9_999_999. Imprima o
    // status e a mensagem para os três casos de teste.
}
