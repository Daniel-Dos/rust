// O ? também funciona em Option: None encerra a função cedo.

fn inicial(nome: Option<&str>) -> Option<char> {
    let nome = nome?;
    nome.chars().next()
}

fn main() {
    println!("{:?}", inicial(Some("Rust")));
    println!("{:?}", inicial(Some("")));
    println!("{:?}", inicial(None));
}
