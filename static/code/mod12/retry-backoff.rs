use std::time::Duration;

// Simula uma chamada instável: falha nas duas primeiras tentativas.
async fn buscar_preco(tentativa: u32) -> Result<u32, String> {
    tokio::time::sleep(Duration::from_millis(5)).await;
    if tentativa < 3 {
        Err(format!("falha transitória na tentativa {tentativa}"))
    } else {
        Ok(1500)
    }
}

async fn com_retry(max_tentativas: u32) -> Result<u32, String> {
    // Espera inicial pequena; dobra a cada falha, com teto.
    let mut espera = Duration::from_millis(10);

    for tentativa in 1..=max_tentativas {
        match buscar_preco(tentativa).await {
            Ok(valor) => return Ok(valor),
            Err(erro) if tentativa == max_tentativas => return Err(erro),
            Err(erro) => {
                println!("{erro}; aguardando {espera:?}");
                tokio::time::sleep(espera).await;
                espera = (espera * 2).min(Duration::from_millis(80));
            }
        }
    }
    unreachable!("o laço sempre retorna")
}

#[tokio::main]
async fn main() {
    match com_retry(4).await {
        Ok(preco) => println!("preco: {preco}"),
        Err(erro) => println!("desisti: {erro}"),
    }
}
