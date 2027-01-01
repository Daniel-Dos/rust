//! Metodologia mínima de benchmark: baseline, aquecimento, mediana e
//! `black_box`. Números variam por máquina; o que importa é medir os dois
//! lados com o mesmo protocolo e conferir o resultado.
//!
//! Rode com `rustc --edition 2024 -O bench_metodologia.rs -o /tmp/bench`.

use std::hint::black_box;
use std::time::{Duration, Instant};

fn gerar_texto(linhas: usize) -> String {
    let mut texto = String::new();
    for i in 0..linhas {
        texto.push_str(&format!("sku-{i:06}=valor-{i:06}-payload
"));
    }
    texto
}

/// Baseline: copia chave e valor para `String` novas em cada linha.
fn parse_com_copia(texto: &str) -> Vec<(String, String)> {
    let mut saida = Vec::new();
    for linha in texto.lines() {
        if let Some((chave, valor)) = linha.split_once('=') {
            saida.push((chave.to_owned(), valor.to_owned()));
        }
    }
    saida
}

/// Versão zero-copy: cada par empresta fatias do texto original.
fn parse_zero_copy(texto: &str) -> Vec<(&str, &str)> {
    let mut saida = Vec::new();
    for linha in texto.lines() {
        if let Some((chave, valor)) = linha.split_once('=') {
            saida.push((chave, valor));
        }
    }
    saida
}

fn assinatura(pares: usize, bytes: usize) -> usize {
    pares.wrapping_mul(131).wrapping_add(bytes)
}

/// Mede a mediana de várias amostras depois de um aquecimento.
fn mediana(mut amostras: Vec<Duration>) -> Duration {
    amostras.sort();
    amostras[amostras.len() / 2]
}

fn medir<F: FnMut() -> usize>(mut funcao: F, amostras: usize) -> Duration {
    black_box(funcao());
    let mut tempos = Vec::with_capacity(amostras);
    for _ in 0..amostras {
        let inicio = Instant::now();
        let resultado = funcao();
        let duracao = inicio.elapsed();
        black_box(resultado);
        tempos.push(duracao);
    }
    mediana(tempos)
}

fn main() {
    let texto = gerar_texto(8_000);

    let copia = parse_com_copia(&texto);
    let zero = parse_zero_copy(&texto);
    assert_eq!(copia.len(), zero.len());
    let esperado = assinatura(
        zero.len(),
        zero.iter().map(|(c, v)| c.len() + v.len()).sum(),
    );
    let copia_assinatura = assinatura(
        copia.len(),
        copia.iter().map(|(c, v)| c.len() + v.len()).sum(),
    );
    assert_eq!(copia_assinatura, esperado);

    let baseline = medir(
        || {
            let pares = parse_com_copia(black_box(&texto));
            assinatura(pares.len(), pares.iter().map(|(c, v)| c.len() + v.len()).sum())
        },
        25,
    );
    let zero_copy = medir(
        || {
            let pares = parse_zero_copy(black_box(&texto));
            assinatura(pares.len(), pares.iter().map(|(c, v)| c.len() + v.len()).sum())
        },
        25,
    );
    let razao = baseline.as_secs_f64() / zero_copy.as_secs_f64();

    println!("assinatura conferida: {esperado}");
    println!("baseline com cópia mediana: {:.3} ms", baseline.as_secs_f64() * 1000.0);
    println!("zero-copy mediana:          {:.3} ms", zero_copy.as_secs_f64() * 1000.0);
    println!("razão baseline/zero-copy: {razao:.2}x");
}
