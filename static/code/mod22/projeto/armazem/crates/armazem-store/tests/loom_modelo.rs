//! Modelo determinístico com `loom` do padrão CAS usado nas aulas.
//!
//! Execute com:
//! `cargo test -p armazem-store --test loom_modelo --release`

use loom::sync::Arc;
use loom::sync::atomic::{AtomicUsize, Ordering};
use loom::thread;

fn incrementar(contador: &AtomicUsize) {
    loop {
        let atual = contador.load(Ordering::Relaxed);
        if contador
            .compare_exchange(atual, atual + 1, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            break;
        }
    }
}

#[test]
fn dois_incrementos_com_cas_sempre_somam_dois() {
    loom::model(|| {
        let contador = Arc::new(AtomicUsize::new(0));

        let primeiro = Arc::clone(&contador);
        let t1 = thread::spawn(move || incrementar(&primeiro));

        let segundo = Arc::clone(&contador);
        let t2 = thread::spawn(move || incrementar(&segundo));

        t1.join().unwrap();
        t2.join().unwrap();

        assert_eq!(contador.load(Ordering::Relaxed), 2);
    });
}
