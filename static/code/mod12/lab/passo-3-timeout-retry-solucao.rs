use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex};

#[derive(Debug, Clone)]
struct Bruto {
    sku: &'static str,
    quantidade: i32,
}

fn brutos() -> Vec<Bruto> {
    vec![
        Bruto { sku: "SKU-002", quantidade: 1 },
        Bruto { sku: "SKU-001", quantidade: 2 },
        Bruto { sku: "SKU-003", quantidade: 0 },
        Bruto { sku: "SKU-004", quantidade: 3 },
    ]
}

fn validar(bruto: &Bruto) -> bool {
    bruto.quantidade > 0
}

// Serviço instável: o SKU-002 falha nas duas primeiras tentativas.
async fn buscar_preco(sku: &str, tentativa: u32) -> Result<i64, String> {
    tokio::time::sleep(Duration::from_millis(5)).await;
    match sku {
        "SKU-002" if tentativa < 3 => Err("preço indisponível".to_owned()),
        "SKU-001" => Ok(1000),
        "SKU-002" => Ok(1500),
        "SKU-004" => Ok(700),
        outro => Err(format!("SKU desconhecido: {outro}")),
    }
}

async fn preco_com_retry(sku: &str) -> Result<i64, String> {
    let mut espera = Duration::from_millis(5);

    for tentativa in 1..=3 {
        // Cada tentativa tem seu próprio limite de tempo.
        let resultado = tokio::time::timeout(
            Duration::from_millis(50),
            buscar_preco(sku, tentativa),
        )
        .await;

        match resultado {
            Ok(Ok(preco)) => return Ok(preco),
            Ok(Err(erro)) if tentativa == 3 => return Err(erro),
            Ok(Err(_)) | Err(_) => {
                tokio::time::sleep(espera).await;
                espera *= 2;
            }
        }
    }
    unreachable!("o laço sempre retorna")
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel::<Bruto>(2);
    let receptor = Arc::new(Mutex::new(rx));

    let mut workers = Vec::new();
    for _ in 0..2 {
        let receptor = Arc::clone(&receptor);
        workers.push(tokio::spawn(async move {
            let mut validos = Vec::new();
            let mut rejeitados = 0;

            loop {
                let item = {
                    let mut rx = receptor.lock().await;
                    rx.recv().await
                };

                match item {
                    Some(bruto) if validar(&bruto) => match preco_com_retry(bruto.sku).await {
                        Ok(preco) => {
                            validos.push((bruto.sku, bruto.quantidade, preco));
                        }
                        Err(_) => rejeitados += 1,
                    },
                    Some(_) => rejeitados += 1,
                    None => break,
                }
            }

            (validos, rejeitados)
        }));
    }

    for bruto in brutos() {
        tx.send(bruto).await.unwrap();
    }
    drop(tx);

    let mut validos = Vec::new();
    let mut rejeitados = 0;
    for worker in workers {
        let (mut v, r) = worker.await.unwrap();
        validos.append(&mut v);
        rejeitados += r;
    }
    validos.sort_unstable_by_key(|(sku, _, _)| *sku);

    println!("validos: {}", validos.len());
    println!("rejeitados: {rejeitados}");
    for (sku, quantidade, preco) in validos {
        println!(
            "{sku}: {quantidade} x {preco} = {} centavos",
            i64::from(quantidade) * preco
        );
    }
}
