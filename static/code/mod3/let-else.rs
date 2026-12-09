// `let ... else`: caminho feliz em cima, saída divergente no `else`.

fn main() {
    let dados = vec![Some(10), None, Some(30)];

    for dado in dados {
        let Some(numero) = dado else {
            println!("Ignorando valor ausente");
            continue; // o `else` precisa divergir: `continue` serve
        };
        println!("Número válido: {numero}");
    }

    println!("{}", descrever_idade(Some(30)));
    println!("{}", descrever_idade(None));
}

fn descrever_idade(idade: Option<u32>) -> String {
    let Some(anos) = idade else {
        return String::from("idade desconhecida"); // `return` também diverge
    };
    format!("{anos} anos")
}
