//! Publicação segura entre threads com `Release` e `Acquire`.
//!
//! O `store(Relaxed)` dos dados não pode ser reordenado depois do
//! `store(Release)` da flag; o `load(Acquire)` da flag garante que o
//! `load(Relaxed)` dos dados enxergue o valor publicado.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let dados = Arc::new(AtomicUsize::new(0));
    let pronto = Arc::new(AtomicUsize::new(0));

    let dados_produtor = Arc::clone(&dados);
    let pronto_produtor = Arc::clone(&pronto);
    let produtor = thread::spawn(move || {
        dados_produtor.store(42, Ordering::Relaxed);
        pronto_produtor.store(1, Ordering::Release);
    });

    while pronto.load(Ordering::Acquire) == 0 {
        thread::yield_now();
    }
    let valor = dados.load(Ordering::Relaxed);
    produtor.join().expect("produtor sem panic");

    println!("dados={valor}");
    println!("flag={}", pronto.load(Ordering::Relaxed));
    println!("total={}", valor + 8);
}
