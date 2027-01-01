//! Layout AoS versus SoA e o efeito de uma cache line.
//!
//! O exemplo é determinístico de propósito: mostra o tamanho das estruturas,
//! o padding de alinhamento e a diferença de layout sem depender de tempo.
//! Rode com `rustc --edition 2024 cache_layout.rs -o /tmp/cache_layout`.

#![allow(dead_code)]

use std::mem::{align_of, size_of};
use std::sync::atomic::AtomicU64;

const CACHE_LINE: usize = 64;

#[derive(Clone, Copy)]
struct Aos {
    chave: u64,
    valor: u64,
    ativo: bool,
}

struct Soa {
    chaves: Vec<u64>,
    valores: Vec<u64>,
    ativos: Vec<u8>,
}

impl Soa {
    fn nova(entradas: &[Aos]) -> Self {
        let mut soa = Self {
            chaves: Vec::with_capacity(entradas.len()),
            valores: Vec::with_capacity(entradas.len()),
            ativos: Vec::with_capacity(entradas.len()),
        };
        for entrada in entradas {
            soa.chaves.push(entrada.chave);
            soa.valores.push(entrada.valor);
            soa.ativos.push(u8::from(entrada.ativo));
        }
        soa
    }

    fn somar_ativos(&self) -> u64 {
        let mut total = 0u64;
        for (i, &ativo) in self.ativos.iter().enumerate() {
            if ativo != 0 {
                total += self.chaves[i];
            }
        }
        total
    }
}

fn somar_ativos_aos(entradas: &[Aos]) -> u64 {
    let mut total = 0u64;
    for entrada in entradas {
        if entrada.ativo {
            total += entrada.chave;
        }
    }
    total
}

/// Dois contadores independentes sem alinhamento: caem na mesma cache line.
struct ContadoresJuntos {
    a: AtomicU64,
    b: AtomicU64,
}

/// Cada contador ocupa a própria cache line; writes de threads diferentes não
/// invalidam a linha uma da outra.
#[repr(align(64))]
struct ContadorAlinhado(AtomicU64);

fn main() {
    let mut entradas = Vec::new();
    for i in 0..2_000u64 {
        entradas.push(Aos {
            chave: i,
            valor: i * 10,
            ativo: i % 2 == 0,
        });
    }
    let soa = Soa::nova(&entradas);

    let soma_aos = somar_ativos_aos(&entradas);
    let soma_soa = soa.somar_ativos();
    assert_eq!(soma_aos, soma_soa);

    println!("cache line considerada: {CACHE_LINE} bytes");
    println!(
        "Aos: {} bytes (align {}): chave, valor e ativo juntos",
        size_of::<Aos>(),
        align_of::<Aos>()
    );
    println!(
        "Soa: {} bytes (3 Vec, align {}): campos separados por coluna",
        size_of::<Soa>(),
        align_of::<Soa>()
    );
    println!("soma AoS: {soma_aos}");
    println!("soma SoA: {soma_soa}");
    println!(
        "ContadoresJuntos: {} bytes: dois atomicos na mesma linha",
        size_of::<ContadoresJuntos>()
    );
    println!(
        "ContadorAlinhado: {} bytes: um atomic por linha",
        size_of::<ContadorAlinhado>()
    );
    assert_eq!(size_of::<ContadoresJuntos>(), 16);
    assert_eq!(size_of::<ContadorAlinhado>(), CACHE_LINE);
}
