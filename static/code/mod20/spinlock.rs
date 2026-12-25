//! Spinlock mínimo com `AtomicBool` e `UnsafeCell`.
//!
//! O `unsafe` aqui é proposital e será destrinchado no módulo de `unsafe` e
//! FFI; por enquanto observe o contrato: o lock só é liberado no `Drop` do
//! guard e o `Acquire`/`Release` publica a escrita para a próxima thread.

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

struct SpinLock<T> {
    ocupado: AtomicBool,
    valor: UnsafeCell<T>,
}

// O `UnsafeCell` não é `Sync`; o lock garante acesso exclusivo.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    fn novo(valor: T) -> Self {
        Self {
            ocupado: AtomicBool::new(false),
            valor: UnsafeCell::new(valor),
        }
    }

    fn lock(&self) -> SpinGuard<'_, T> {
        while self
            .ocupado
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            while self.ocupado.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        }
        SpinGuard { lock: self }
    }
}

struct SpinGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> Deref for SpinGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: o guard garante posse exclusiva até o Drop.
        unsafe { &*self.lock.valor.get() }
    }
}

impl<T> DerefMut for SpinGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: o guard garante posse exclusiva até o Drop.
        unsafe { &mut *self.lock.valor.get() }
    }
}

impl<T> Drop for SpinGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.ocupado.store(false, Ordering::Release);
    }
}

fn main() {
    let contador = Arc::new(SpinLock::novo(0_usize));
    let mut handles = Vec::new();

    for _ in 0..2 {
        let contador = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            for _ in 0..1_000 {
                let mut guard = contador.lock();
                *guard += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().expect("thread sem panic");
    }
    println!("total={}", *contador.lock());
}
