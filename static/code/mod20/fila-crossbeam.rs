//! Fila limitada lock-free com `ArrayQueue`: `push` pode devolver `Err` (cheia)
//! e `pop` pode devolver `None` (vazia); não há bloqueio.
//!
//! Dependência: `crossbeam-queue = "0.3"` no `Cargo.toml`.

use crossbeam_queue::ArrayQueue;

fn main() {
    let fila = ArrayQueue::new(3);

    for valor in [1, 2, 3] {
        fila.push(valor).expect("capacidade 3");
        println!("push {valor}: ok");
    }
    match fila.push(4) {
        Ok(()) => println!("push 4: inesperado"),
        Err(valor) => println!("push {valor}: fila cheia"),
    }

    println!("pop: {:?}", fila.pop());
    println!("pop: {:?}", fila.pop());
    println!(
        "push 4: {:?}",
        fila.push(4).map_err(|valor| format!("cheia ({valor})"))
    );
    println!("pop: {:?}", fila.pop());
    println!("pop: {:?}", fila.pop());
    println!("pop: {:?}", fila.pop());
}
