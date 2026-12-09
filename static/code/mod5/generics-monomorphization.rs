// O compilador cria uma versão da função para cada tipo usado.

fn tipo_de<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    let numero = 42;
    let texto = String::from("Rust");

    println!("numero: {}", tipo_de(&numero));
    println!("texto: {}", tipo_de(&texto));

    // As duas chamadas usam a mesma definição genérica, mas o binário
    // contém duas versões especializadas: uma para i32, outra para String.
    println!("tamanho de i32: {} bytes", std::mem::size_of::<i32>());
    println!(
        "tamanho de String na stack: {} bytes",
        std::mem::size_of::<String>()
    );
}
