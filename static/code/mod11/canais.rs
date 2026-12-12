use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn main() {
    // Demonstração determinística de fila cheia, em thread única e sem
    // timing: produtor e consumidor são a mesma thread, então só `try_send`
    // pode ser usado aqui (um `send` bloquearia para sempre).
    let (tx_demo, rx_demo) = mpsc::sync_channel::<u32>(2);
    tx_demo.try_send(10).unwrap();
    tx_demo.try_send(11).unwrap();
    match tx_demo.try_send(12) {
        Err(mpsc::TrySendError::Full(_)) => {
            println!("fila cheia: terceira tentativa recusada (Full)");
        }
        Ok(()) => panic!("a fila da demonstração deveria estar cheia"),
        Err(mpsc::TrySendError::Disconnected(_)) => {
            panic!("o receiver da demonstração continua vivo nesta thread")
        }
    }
    let primeiro = rx_demo.recv().unwrap(); // libera uma vaga; há item, não bloqueia
    let aceito = tx_demo.try_send(13).is_ok();
    println!("um recv liberou vaga: item {primeiro} saiu, novo try_send aceito: {aceito}");

    // Fila limitada: o produtor bloqueia quando há 2 itens esperando.
    let (tx, rx) = mpsc::sync_channel::<u32>(2);

    // `Receiver` não é clonável: dois workers compartilham um único
    // receiver dentro de `Arc<Mutex<_>>` (lock só para tirar o próximo item).
    let receptor = Arc::new(Mutex::new(rx));
    let (tx_resultado, rx_resultado) = mpsc::channel::<u32>();

    let mut workers = Vec::new();
    for _ in 0..2 {
        let receptor = Arc::clone(&receptor);
        let tx_resultado = tx_resultado.clone();
        workers.push(thread::spawn(move || {
            loop {
                let item = {
                    // O guard morre no fim deste bloco, antes de processar:
                    // segurar o lock durante o processamento serializaria
                    // os workers à toa.
                    let rx = receptor.lock().unwrap();
                    rx.recv()
                };
                match item {
                    Ok(n) => tx_resultado.send(n * n).unwrap(),
                    Err(_) => break, // todos os Sender caíram: fila fechou
                }
            }
        }));
    }
    drop(tx_resultado);

    for n in 0..6 {
        tx.send(n).unwrap();
    }
    drop(tx); // sem isto os workers nunca veem o fim da fila

    let mut resultados: Vec<u32> = rx_resultado.iter().collect();
    resultados.sort_unstable(); // ordem de chegada é não determinística
    println!("resultados ordenados: {resultados:?}");

    for worker in workers {
        worker.join().unwrap();
    }
}
