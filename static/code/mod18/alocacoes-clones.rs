use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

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

fn resumir_com_clones(linhas: &[String]) -> (usize, u64) {
    let campos: Vec<Vec<String>> = linhas
        .iter()
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect();
    let validos: Vec<Vec<String>> = campos
        .into_iter()
        .filter(|c| c.len() == 5 && c[4].parse::<u32>().is_ok_and(|e| e > 0))
        .map(|c| c.clone())
        .collect();
    let total = validos.iter().fold(0u64, |acc, c| {
        let preco: u64 = c[3].parse().unwrap_or(0);
        let estoque: u32 = c[4].parse().unwrap_or(0);
        acc.wrapping_add(preco * estoque as u64)
    });
    (validos.len(), total)
}

fn resumir_emprestado(linhas: &[String]) -> (usize, u64) {
    let mut qtd = 0usize;
    let mut total = 0u64;
    for linha in linhas {
        let mut campos = linha.split(',');
        let (Some(_sku), Some(_nome), Some(_categoria), Some(preco), Some(estoque), None) = (
            campos.next(),
            campos.next(),
            campos.next(),
            campos.next(),
            campos.next(),
            campos.next(),
        ) else {
            continue;
        };
        let (Ok(preco), Ok(estoque)) = (preco.parse::<u64>(), estoque.parse::<u32>())
        else {
            continue;
        };
        if estoque == 0 {
            continue;
        }
        qtd += 1;
        total = total.wrapping_add(preco * estoque as u64);
    }
    (qtd, total)
}

fn main() {
    let linhas: Vec<String> = (0..2_000)
        .map(|i| {
            let estoque = i % 5;
            format!(
                "SKU-{i:06},Produto {i},teclado,{},{}",
                1_000 + (i % 500),
                estoque
            )
        })
        .collect();

    resetar();
    let com_clones = resumir_com_clones(&linhas);
    let (aloc_clones, bytes_clones) = contagem();

    resetar();
    let emprestado = resumir_emprestado(&linhas);
    let (aloc_emprestado, bytes_emprestado) = contagem();

    println!(
        "com clones: qtd={} total={} alocacoes={} bytes={}",
        com_clones.0, com_clones.1, aloc_clones, bytes_clones
    );
    println!(
        "emprestado: qtd={} total={} alocacoes={} bytes={}",
        emprestado.0, emprestado.1, aloc_emprestado, bytes_emprestado
    );
    println!("mesmo resultado: {}", com_clones == emprestado);
}
