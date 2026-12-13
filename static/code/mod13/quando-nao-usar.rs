// Função: tipada, testável e com mensagem de erro apontando o argumento.
fn validar_quantidade(quantidade: i32) -> Result<i32, String> {
    if (1..=999).contains(&quantidade) {
        Ok(quantidade)
    } else {
        Err(format!("quantidade fora da faixa: {quantidade}"))
    }
}

// Macro: mesmo comportamento, mas o erro aparece no local da chamada.
// Note que `$quantidade` é avaliado duas vezes nesta expansão.
macro_rules! validar_quantidade_macro {
    ($quantidade:expr) => {
        if (1..=999).contains(&$quantidade) {
            Ok($quantidade)
        } else {
            Err(format!("quantidade fora da faixa: {}", $quantidade))
        }
    };
}

fn main() {
    let quantidade = 0;

    println!("funcao: {:?}", validar_quantidade(quantidade));
    println!("macro: {:?}", validar_quantidade_macro!(quantidade));
    println!("valido: {:?}", validar_quantidade(3));
}
