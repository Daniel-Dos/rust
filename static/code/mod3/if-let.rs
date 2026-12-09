// `if let` é um `match` de um braço só.

fn main() {
    let configuracao: Option<&str> = Some("produção");

    if let Some(ambiente) = configuracao {
        println!("Ambiente: {ambiente}");
    }

    // Com `else`, tratamos o caso que sobrou.
    let talvez: Option<i32> = None;
    if let Some(valor) = talvez {
        println!("Valor: {valor}");
    } else {
        println!("Sem valor");
    }

    // `else if let` convive com `else if` comum.
    let codigo = 404;
    if codigo == 200 {
        println!("OK");
    } else if let 400..=499 = codigo {
        println!("Erro do cliente");
    } else if codigo == 500 {
        println!("Erro do servidor");
    } else {
        println!("Outro código: {codigo}");
    }
}
