struct Produto {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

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

fn main() {
    let (sku, nome, preco_centavos) = ("", " ", 4990);

    let erros = validar_campos!("sku" => sku, "nome" => nome);

    if erros.is_empty() {
        let produto = Produto {
            sku: sku.trim().to_owned(),
            nome: nome.trim().to_owned(),
            preco_centavos,
        };
        println!(
            "produto: {} / {} / {} centavos",
            produto.sku, produto.nome, produto.preco_centavos
        );
    } else {
        for erro in &erros {
            println!("erro: {erro}");
        }
    }

    // TODO: mova `validar_campos!` para um `mod dominio` com `#[macro_export]`
    // e crie `validar_ou_erro!` que junta os erros em um `Result<(), String>`
    // com `join("; ")`, para devolver uma mensagem só na borda da API.
}
