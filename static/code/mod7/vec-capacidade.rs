// Capacidade é espaço reservado; tamanho é uso real.

fn main() {
    let mut estoque: Vec<&str> = Vec::with_capacity(2);
    println!("len = {}, cap = {}", estoque.len(), estoque.capacity());

    estoque.push("Teclado");
    estoque.push("Mouse");
    println!("len = {}, cap = {}", estoque.len(), estoque.capacity());

    // Reserva espaço para evitar realocações durante os próximos pushes.
    estoque.reserve(8);
    println!("cap após reserve = {}", estoque.capacity());

    // Devolve o espaço não usado ao alocador.
    estoque.shrink_to_fit();
    println!("cap após shrink = {}", estoque.capacity());
}
