//! Contador concorrente com `try_update` (o antigo `fetch_update`) e uma
//! troca manual com `compare_exchange_weak`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let contador = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let contador = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            for _ in 0..1_000 {
                contador
                    .try_update(Ordering::Relaxed, Ordering::Relaxed, |atual| {
                        Some(atual + 1)
                    })
                    .expect("o fechamento sempre devolve Some");
            }
        }));
    }

    for handle in handles {
        handle.join().expect("thread sem panic");
    }
    println!("total={}", contador.load(Ordering::Relaxed));

    // O mesmo incremento escrito à mão com compare_exchange_weak:
    let alvo = Arc::new(AtomicUsize::new(10));
    let mut anterior = alvo.load(Ordering::Acquire);
    loop {
        let desejado = anterior + 5;
        match alvo.compare_exchange_weak(
            anterior,
            desejado,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => break,
            Err(atual) => anterior = atual,
        }
    }
    println!("cas={}", alvo.load(Ordering::Relaxed));
}
