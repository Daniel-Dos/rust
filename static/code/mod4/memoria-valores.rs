// Onde cada valor mora: stack para tamanhos fixos, heap para dados que crescem.

fn main() {
    let numero = 42u32;
    let texto = String::from("hello");

    // Tipos de tamanho fixo cabem inteiros na stack.
    println!("numero ocupa {} bytes na stack", std::mem::size_of_val(&numero));

    // String guarda três campos na stack: ponteiro, tamanho e capacidade.
    println!("String ocupa {} bytes na stack", std::mem::size_of_val(&texto));
    println!("conteúdo: len = {}, cap = {}", texto.len(), texto.capacity());

    // O texto em si vive no heap; este é o endereço apontado pela String.
    println!("endereço do heap: {:p}", texto.as_ptr());
}
