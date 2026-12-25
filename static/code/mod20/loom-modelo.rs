//! Modelo `loom` para um contador com CAS: o modelo explora os
//! entrelaçamentos possíveis e o teste exige que o total seja sempre 2.
//!
//! Dependência de teste:
//! `loom = "0.7"` em `[dev-dependencies]`.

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
