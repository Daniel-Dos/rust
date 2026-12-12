use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

fn main() {
    // Contador de progresso: cada incremento é independente, então
    // `Relaxed` basta: ninguém lê outra memória por causa dele.
    let processados = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..10 {
                    processados.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("processados: {}", processados.load(Ordering::Relaxed));

    // Flag de parada: a flag coordena uma decisão entre threads.
    // Aqui vai `SeqCst` de propósito (o default seguro da aula). Como ela
    // não publica outro dado, `Relaxed` também serviria neste caso. O
    // sinal já chegou quando os workers começam; eles conferem a flag
    // antes de cada item e saem sem processar.
    let parar = AtomicBool::new(true);
    let apos_parada = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..10 {
                    if parar.load(Ordering::SeqCst) {
                        break;
                    }
                    apos_parada.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("itens após a parada: {}", apos_parada.load(Ordering::Relaxed));
}
