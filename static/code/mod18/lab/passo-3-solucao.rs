use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rayon::prelude::*;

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

const SEED: u64 = 42;
const REGISTROS: usize = 5_000;
const CATEGORIAS: [&str; 5] = ["teclado", "mouse", "monitor", "cabo", "webcam"];

struct Resumo {
    total: usize,
    rejeitados: usize,
    checksum: u64,
    por_categoria: Vec<(String, usize, u64)>,
}

fn gerar_linhas(seed: u64, quantidade: usize) -> Vec<String> {
    let mut estado = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut linhas = Vec::with_capacity(quantidade);
    for i in 0..quantidade {
        estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let categoria = CATEGORIAS[((estado >> 33) as usize) % CATEGORIAS.len()];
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

fn indice_categoria(nome: &str) -> Option<usize> {
    CATEGORIAS.iter().position(|categoria| *categoria == nome)
}

/// Otimizado: parsing por emprestimo, sem clones nem vetores intermediarios,
/// agregacao por thread em arrays na stack e reducao por soma.
fn importar(linhas: &[String]) -> Resumo {
    let (qtd, valor, checksum, total, rejeitados) = linhas
        .par_iter()
        .fold(
            || ([0usize; 5], [0u64; 5], 0u64, 0usize, 0usize),
            |(mut qtd, mut valor, mut checksum, mut total, mut rejeitados), linha| {
                let mut campos = linha.split(',');
                let (
                    Some(sku),
                    Some(_nome),
                    Some(categoria),
                    Some(preco),
                    Some(estoque),
                    None,
                ) = (
                    campos.next(),
                    campos.next(),
                    campos.next(),
                    campos.next(),
                    campos.next(),
                    campos.next(),
                )
                else {
                    rejeitados += 1;
                    return (qtd, valor, checksum, total, rejeitados);
                };

                let (Ok(preco), Ok(estoque)) =
                    (preco.parse::<u64>(), estoque.parse::<u32>())
                else {
                    rejeitados += 1;
                    return (qtd, valor, checksum, total, rejeitados);
                };
                let Some(idx) = indice_categoria(categoria) else {
                    rejeitados += 1;
                    return (qtd, valor, checksum, total, rejeitados);
                };
                if preco == 0 || estoque == 0 {
                    rejeitados += 1;
                    return (qtd, valor, checksum, total, rejeitados);
                }

                total += 1;
                checksum = checksum.wrapping_add(hash_registro(sku, preco, estoque));
                qtd[idx] += 1;
                valor[idx] = valor[idx].wrapping_add(preco * estoque as u64);
                (qtd, valor, checksum, total, rejeitados)
            },
        )
        .reduce(
            || ([0usize; 5], [0u64; 5], 0u64, 0usize, 0usize),
            |(mut q1, mut v1, c1, t1, r1), (q2, v2, c2, t2, r2)| {
                for i in 0..5 {
                    q1[i] += q2[i];
                    v1[i] = v1[i].wrapping_add(v2[i]);
                }
                (q1, v1, c1.wrapping_add(c2), t1 + t2, r1 + r2)
            },
        );

    let mut por_categoria: Vec<(String, usize, u64)> = CATEGORIAS
        .iter()
        .enumerate()
        .filter(|(indice, _)| qtd[*indice] > 0)
        .map(|(indice, categoria)| {
            ((*categoria).to_string(), qtd[indice], valor[indice])
        })
        .collect();
    por_categoria.sort_by(|a, b| a.0.cmp(&b.0));

    Resumo {
        total,
        rejeitados,
        checksum,
        por_categoria,
    }
}

fn main() {
    // Inicializa o pool antes de medir para nao contar a criacao das threads.
    let _ = rayon::current_num_threads();
    let inicio = Instant::now();
    let linhas = gerar_linhas(SEED, REGISTROS);
    let tempo_geracao = inicio.elapsed();

    ALOCACOES.store(0, Ordering::Relaxed);
    BYTES.store(0, Ordering::Relaxed);
    let inicio = Instant::now();
    let resumo = importar(&linhas);
    let tempo_importacao = inicio.elapsed();
    let alocacoes = ALOCACOES.load(Ordering::Relaxed);
    let bytes = BYTES.load(Ordering::Relaxed);

    println!("passo 3: otimizado");
    println!(
        "total={} rejeitados={} checksum={}",
        resumo.total, resumo.rejeitados, resumo.checksum
    );
    println!("alocacoes={alocacoes} bytes={bytes}");
    println!(
        "tempo_geracao_us={} tempo_importacao_us={}",
        tempo_geracao.as_micros(),
        tempo_importacao.as_micros()
    );
    println!("categorias:");
    for (categoria, qtd, valor) in &resumo.por_categoria {
        println!("  {categoria}: qtd={qtd} valor={valor}");
    }
}
