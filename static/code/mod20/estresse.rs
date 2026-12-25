//! Teste de estresse determinístico na contagem final: cada thread faz
//! `fetch_add` e o total tem de bater com `THREADS * POR_THREAD`.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

const THREADS: usize = 4;
const POR_THREAD: usize = 2_000;

fn main() {
    let contador = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(THREADS);

    for _ in 0..THREADS {
        let contador = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            for _ in 0..POR_THREAD {
                contador.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for handle in handles {
        handle.join().expect("thread sem panic");
    }

    println!("esperado={}", THREADS * POR_THREAD);
    println!("obtido={}", contador.load(Ordering::Relaxed));
}
