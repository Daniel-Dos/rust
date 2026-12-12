use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    // Estado mutável compartilhado: `Arc` reparte a posse,
    // `Mutex` garante um escritor (e um leitor) por vez.
    let contador = Arc::new(Mutex::new(0));
    thread::scope(|s| {
        for _ in 0..4 {
            let contador = Arc::clone(&contador);
            s.spawn(move || {
                for _ in 0..10 {
                    // O guard é temporário: o lock cai no fim da linha.
                    *contador.lock().unwrap() += 1;
                }
            });
        }
    });
    println!("contador (4 threads x 10): {}", contador.lock().unwrap());

    // Leitura domina: `RwLock` deixa vários leitores ao mesmo tempo;
    // escrita continua exclusiva.
    let precos = Arc::new(RwLock::new(vec![3, 1, 4]));
    let leituras = thread::scope(|s| {
        let mut handles = Vec::new();
        for _ in 0..3 {
            let precos = Arc::clone(&precos);
            handles.push(s.spawn(move || precos.read().unwrap().iter().sum::<i32>()));
        }
        handles.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>()
    });
    println!("leituras concorrentes: {leituras:?} (soma = 8)");

    precos.write().unwrap().push(2);
    println!("soma após a escrita: {}", precos.read().unwrap().iter().sum::<i32>());
}
