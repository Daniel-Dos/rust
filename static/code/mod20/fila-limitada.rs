//! Backpressure com `sync_channel`: quando a fila está cheia, `try_send`
//! devolve `Full` sem bloquear; liberar uma vaga permite reenviar.

use std::sync::mpsc::{self, TrySendError};

fn main() {
    let (tx, rx) = mpsc::sync_channel::<u32>(2);

    for valor in [10, 20] {
        tx.try_send(valor).expect("cabe na fila de capacidade 2");
        println!("enfileirado: {valor}");
    }

    match tx.try_send(30) {
        Ok(()) => println!("inesperado: 30 entrou"),
        Err(TrySendError::Full(valor)) => println!("fila cheia: {valor} recusado"),
        Err(TrySendError::Disconnected(_)) => println!("canal desconectado"),
    }

    for _ in 0..2 {
        println!("recebido: {}", rx.recv().expect("canal aberto"));
    }
    tx.try_send(30).expect("vaga liberada");
    println!("recebido: {}", rx.recv().expect("canal aberto"));
}
