use std::thread;

fn main() {
    let handle = thread::spawn(|| 21 * 2);

    // join() espera a thread; unwrap() aqui significa "esta thread não
    // deveria cair, se cair, propago o panic para a main".
    let resposta = handle.join().unwrap();
    println!("resposta: {resposta}"); // resposta: 42
}
