use std::thread;

fn main() {
    let precos = vec![10, 25, 7, 40];
    // ERRO de propósito: não adicione `move` ainda.
    let handle = thread::spawn(|| precos.iter().sum::<i32>());
    println!("{}", handle.join().unwrap());
}
