// len é quanto está em uso; cap é quanto foi reservado no heap.

fn main() {
    let mut texto = String::with_capacity(4);
    println!("início: len = {}, cap = {}", texto.len(), texto.capacity());

    texto.push_str("rust");
    println!("depois de \"rust\": len = {}, cap = {}", texto.len(), texto.capacity());

    texto.push_str(" é seguro");
    println!(
        "depois de crescer: len = {}, cap = {}",
        texto.len(),
        texto.capacity()
    );
}
