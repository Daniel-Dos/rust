// `macro_rules!` casa padrões de sintaxe e expande código em compilação.
// Não é substituição de texto: os fragmentos são validados como Rust.
macro_rules! rotulo {
    // Um braço por formato aceito: ident, expressão simples e par de valores.
    ($nome:ident) => {
        stringify!($nome).to_string()
    };
    ($nome:expr) => {
        $nome.to_string()
    };
    ($nome:expr, $unidade:expr) => {
        format!("{} {}", $nome, $unidade)
    };
}

macro_rules! total {
    ($quantidade:expr, $preco:expr) => {
        $quantidade * $preco
    };
}

fn main() {
    let quantidade = 2;

    println!("rotulo: {}", rotulo!(quantidade));
    println!("rotulo: {}", rotulo!(42));
    println!("rotulo: {}", rotulo!(10, "un"));
    println!("total: {}", total!(quantidade, 1050));
}
