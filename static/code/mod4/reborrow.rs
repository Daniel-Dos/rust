// Reborrow: uma referência mutável pode ser emprestada novamente sem ser movida.

fn main() {
    let mut texto = String::from("Rust");

    let r = &mut texto;
    adicionar(r); // reborrow implícito de *r
    adicionar(r); // r continua utilizável
    println!("{texto}");
}

fn adicionar(s: &mut String) {
    s.push('!');
}
