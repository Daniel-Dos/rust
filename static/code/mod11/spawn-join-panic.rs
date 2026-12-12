use std::thread;

fn main() {
    let handle = thread::spawn(|| panic!("falhou na thread"));

    match handle.join() {
        Ok(()) => println!("ok"),
        Err(_) => println!("join devolveu Err: a thread caiu"),
    }
}
