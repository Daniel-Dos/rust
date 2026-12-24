use std::collections::BTreeMap;

pub const SEED: u64 = 42;
pub const REGISTROS: usize = 5_000;

pub struct Resumo {
    pub total: usize,
    pub rejeitados: usize,
    pub checksum: u64,
    pub por_categoria: Vec<(String, usize, u64)>,
}

#[derive(Clone)]
struct Registro {
    sku: String,
    categoria: String,
    preco_centavos: u64,
    estoque: u32,
}

/// Gera linhas de catalogo deterministicas a partir de uma semente.
pub fn gerar_linhas(seed: u64, quantidade: usize) -> Vec<String> {
    let categorias = ["teclado", "mouse", "monitor", "cabo", "webcam"];
    let mut estado = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut linhas = Vec::with_capacity(quantidade);
    for i in 0..quantidade {
        estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let categoria = categorias[((estado >> 33) as usize) % categorias.len()];
        let preco = 1_000 + (estado >> 40) % 50_000;
        let mut estoque = ((estado >> 20) % 200) as u32;
        if i % 17 == 0 {
            estoque = 0; // linha rejeitada na importacao
        }
        linhas.push(format!(
            "SKU-{i:06},Produto {i},{categoria},{preco},{estoque}"
        ));
    }
    linhas
}

fn parse_registro(linha: &str) -> Option<Registro> {
    let campos: Vec<&str> = linha.split(',').collect();
    if campos.len() != 5 {
        return None;
    }
    let preco_centavos = campos[3].parse().ok()?;
    let estoque: u32 = campos[4].parse().ok()?;
    Some(Registro {
        sku: campos[0].to_string(),
        categoria: campos[2].to_string(),
        preco_centavos,
        estoque,
    })
}

fn hash_registro(sku: &str, preco: u64, estoque: u32) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in sku.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h ^= preco;
    h = h.wrapping_mul(0x0000_0100_0000_01b3);
    h ^= estoque as u64;
    h = h.wrapping_mul(0x0000_0100_0000_01b3);
    h
}

/// Baseline propositalmente ingenuo: aloca em cada etapa e clona registros.
pub fn importar(linhas: &[String]) -> Resumo {
    let mut registros: Vec<Registro> = Vec::new();
    let mut rejeitados = 0usize;
    for linha in linhas {
        match parse_registro(linha) {
            Some(registro) => registros.push(registro),
            None => rejeitados += 1,
        }
    }

    let validos: Vec<Registro> = registros
        .into_iter()
        .filter(|r| {
            if r.estoque == 0 || r.preco_centavos == 0 {
                rejeitados += 1;
                false
            } else {
                true
            }
        })
        .map(|r| r.clone())
        .collect();

    let mut por_categoria: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut checksum = 0u64;
    for registro in &validos {
        checksum = checksum.wrapping_add(hash_registro(
            &registro.sku,
            registro.preco_centavos,
            registro.estoque,
        ));
        let entrada = por_categoria
            .entry(registro.categoria.clone())
            .or_insert((0, 0));
        entrada.0 += 1;
        entrada.1 = entrada
            .1
            .wrapping_add(registro.preco_centavos * registro.estoque as u64);
    }

    let por_categoria = por_categoria
        .into_iter()
        .map(|(categoria, (qtd, valor))| (categoria, qtd, valor))
        .collect();

    Resumo {
        total: validos.len(),
        rejeitados,
        checksum,
        por_categoria,
    }
}

fn imprimir(resumo: &Resumo) {
    println!(
        "total={} rejeitados={} checksum={}",
        resumo.total, resumo.rejeitados, resumo.checksum
    );
    println!("categorias:");
    for (categoria, qtd, valor) in &resumo.por_categoria {
        println!("  {categoria}: qtd={qtd} valor={valor}");
    }
}

fn main() {
    let linhas = gerar_linhas(SEED, REGISTROS);
    let resumo = importar(&linhas);
    println!("passo 1: baseline");
    imprimir(&resumo);
}
