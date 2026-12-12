/// Linha bruta do arquivo de importação do catálogo.
#[derive(Debug, Clone)]
struct Bruto {
    sku: String,
    quantidade: i32,
    preco_centavos: i64,
}

/// Produto já validado, pronto para entrar no catálogo.
#[derive(Debug, Clone)]
struct Produto {
    sku: String,
    quantidade: i32,
    total_centavos: i64,
}

fn validar(bruto: &Bruto) -> Option<Produto> {
    if bruto.sku.is_empty() || bruto.quantidade <= 0 || bruto.preco_centavos <= 0 {
        return None;
    }
    Some(Produto {
        sku: bruto.sku.clone(),
        quantidade: bruto.quantidade,
        total_centavos: i64::from(bruto.quantidade) * bruto.preco_centavos,
    })
}

fn main() {
    let brutos = vec![
        Bruto { sku: "SKU-003".to_owned(), quantidade: 2, preco_centavos: 1500 },
        Bruto { sku: "SKU-001".to_owned(), quantidade: 3, preco_centavos: 1000 },
        Bruto { sku: "SKU-002".to_owned(), quantidade: 0, preco_centavos: 500 },
        Bruto { sku: "SKU-004".to_owned(), quantidade: 1, preco_centavos: 2500 },
        Bruto { sku: String::new(), quantidade: 1, preco_centavos: 100 },
        Bruto { sku: "SKU-005".to_owned(), quantidade: 4, preco_centavos: 0 },
        Bruto { sku: "SKU-006".to_owned(), quantidade: 2, preco_centavos: 700 },
        Bruto { sku: "SKU-007".to_owned(), quantidade: 5, preco_centavos: 300 },
    ];

    // TODO: troque a validação sequencial abaixo por um pool de workers
    // (aulas 2, 3 e 4): fila limitada, N workers, contagens atômicas e
    // resultado coletado e ordenado por SKU.
    let mut validos = Vec::new();
    let mut rejeitados = 0;
    for bruto in &brutos {
        match validar(bruto) {
            Some(produto) => validos.push(produto),
            None => rejeitados += 1,
        }
    }
    validos.sort_by(|a, b| a.sku.cmp(&b.sku));

    println!("processados: {}", brutos.len());
    println!("rejeitados: {rejeitados}");
    for produto in &validos {
        println!(
            "{}: {} x {} = {} centavos",
            produto.sku, produto.quantidade,
            produto.total_centavos / i64::from(produto.quantidade),
            produto.total_centavos
        );
    }
}
