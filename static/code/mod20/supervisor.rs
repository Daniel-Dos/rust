//! Supervisão mínima: um worker que entra em panic é detectado pelo
//! `JoinHandle` e substituído; o estado compartilhado preserva o que já foi
//! confirmado.
//!
//! A mensagem de panic no stderr é esperada: ela mostra o worker falhando
//! enquanto o supervisor continua.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

fn worker(contador: Arc<AtomicUsize>, rx: mpsc::Receiver<Result<usize, ()>>) {
    while let Ok(mensagem) = rx.recv() {
        match mensagem {
            Ok(valor) => {
                contador.fetch_add(valor, Ordering::Relaxed);
            }
            Err(()) => panic!("ordem inválida recebida pelo worker"),
        }
    }
}

fn main() {
    let contador = Arc::new(AtomicUsize::new(0));

    let (tx, rx) = mpsc::sync_channel(2);
    let primeiro_contador = Arc::clone(&contador);
    let primeiro = thread::spawn(move || worker(primeiro_contador, rx));

    for valor in [1, 2, 3] {
        tx.send(Ok(valor)).expect("worker aceita");
    }
    tx.send(Err(())).expect("worker aceita ordem inválida");
    drop(tx);

    println!("panic detectado={}", primeiro.join().is_err());

    // Supervisor reinicia o worker com um canal novo. O contador fica fora do
    // worker para que o que já foi confirmado não se perca na reinicialização.
    let (tx2, rx2) = mpsc::sync_channel(2);
    let segundo_contador = Arc::clone(&contador);
    let segundo = thread::spawn(move || worker(segundo_contador, rx2));
    tx2.send(Ok(3)).expect("worker reiniciado aceita");
    drop(tx2);
    segundo.join().expect("worker reiniciado sem panic");

    println!("total apos reinicio={}", contador.load(Ordering::Relaxed));
}
