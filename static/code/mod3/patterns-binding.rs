// `@` guarda o valor testado enquanto testa o padrão.

fn main() {
    // `id @ 3..=7` testa a faixa e mantém o número em `id`.
    for id in [1, 3, 5, 7, 9] {
        match id {
            id @ 3..=7 => println!("id {id} está na faixa 3..=7"),
            _ => println!("id {id} fora da faixa"),
        }
    }

    // `@` também funciona dentro de variantes de enum.
    enum Mensagem {
        Texto(String),
        Numero(i32),
    }

    let mensagens = vec![
        Mensagem::Numero(5),
        Mensagem::Numero(42),
        Mensagem::Texto(String::from("olá")),
    ];
    for mensagem in mensagens {
        match mensagem {
            Mensagem::Numero(n @ 0..=9) => println!("dígito {n}"),
            Mensagem::Numero(n) => println!("número grande {n}"),
            Mensagem::Texto(t) => println!("texto {t}"),
        }
    }
}
