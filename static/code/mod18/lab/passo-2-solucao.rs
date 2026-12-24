use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct Contador;

static ALOCACOES: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALOCACOES.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static ALLOC: Contador = Contador;

fn resetar() {
    ALOCACOES.store(0, Ordering::Relaxed);
    BYTES.store(0, Ordering::Relaxed);
}

fn contagem() -> (usize, usize) {
    (
        ALOCACOES.load(Ordering::Relaxed),
        BYTES.load(Ordering::Relaxed),
    )
}

const SEED: u64 = 42;
const REGISTROS: usize = 5_000;

#[derive(Clone)]
struct Registro {
    sku: String,
    categoria: String,
    preco_centavos: u64,
    estoque: u32,
}

fn gerar_linhas(seed: u64, quantidade: usize) -> Vec<String> {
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
            estoque = 0;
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

struct Fase {
    alocacoes: usize,
    bytes: usize,
    tempo: Duration,
}

struct Diagnostico {
    total: usize,
    rejeitados: usize,
    checksum: u64,
    por_categoria: Vec<(String, usize, u64)>,
    tempo_geracao: Duration,
    parse: Fase,
    filtro: Fase,
    agregacao: Fase,
}

fn executar(seed: u64, quantidade: usize) -> Diagnostico {
    let inicio = Instant::now();
    let linhas = gerar_linhas(seed, quantidade);
    let tempo_geracao = inicio.elapsed();

    resetar();
    let inicio = Instant::now();
    let mut registros: Vec<Registro> = Vec::new();
    let mut rejeitados = 0usize;
    for linha in &linhas {
        match parse_registro(linha) {
            Some(registro) => registros.push(registro),
            None => rejeitados += 1,
        }
    }
    let tempo_parse = inicio.elapsed();
    let (aloc_parse, bytes_parse) = contagem();
    let parse = Fase {
        alocacoes: aloc_parse,
        bytes: bytes_parse,
        tempo: tempo_parse,
    };

    resetar();
    let inicio = Instant::now();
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
    let tempo_filtro = inicio.elapsed();
    let (aloc_filtro, bytes_filtro) = contagem();
    let filtro = Fase {
        alocacoes: aloc_filtro,
        bytes: bytes_filtro,
        tempo: tempo_filtro,
    };

    resetar();
    let inicio = Instant::now();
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
    let por_categoria: Vec<(String, usize, u64)> = por_categoria
        .into_iter()
        .map(|(categoria, (qtd, valor))| (categoria, qtd, valor))
        .collect();
    let tempo_agregacao = inicio.elapsed();
    let (aloc_agregacao, bytes_agregacao) = contagem();
    let agregacao = Fase {
        alocacoes: aloc_agregacao,
        bytes: bytes_agregacao,
        tempo: tempo_agregacao,
    };

    Diagnostico {
        total: validos.len(),
        rejeitados,
        checksum,
        por_categoria,
        tempo_geracao,
        parse,
        filtro,
        agregacao,
    }
}

fn main() {
    let d = executar(SEED, REGISTROS);
    println!("passo 2: diagnostico");
    println!(
        "total={} rejeitados={} checksum={}",
        d.total, d.rejeitados, d.checksum
    );
    println!(
        "fase parse: alocacoes={} bytes={} tempo_us={}",
        d.parse.alocacoes,
        d.parse.bytes,
        d.parse.tempo.as_micros()
    );
    println!(
        "fase filtro: alocacoes={} bytes={} tempo_us={}",
        d.filtro.alocacoes,
        d.filtro.bytes,
        d.filtro.tempo.as_micros()
    );
    println!(
        "fase agregacao: alocacoes={} bytes={} tempo_us={}",
        d.agregacao.alocacoes,
        d.agregacao.bytes,
        d.agregacao.tempo.as_micros()
    );
    println!(
        "alocacoes totais={} bytes totais={} tempo_geracao_us={}",
        d.parse.alocacoes + d.filtro.alocacoes + d.agregacao.alocacoes,
        d.parse.bytes + d.filtro.bytes + d.agregacao.bytes,
        d.tempo_geracao.as_micros()
    );
    println!("categorias:");
    for (categoria, qtd, valor) in &d.por_categoria {
        println!("  {categoria}: qtd={qtd} valor={valor}");
    }
}
