use std::thread;

fn main() {
    let precos = vec![10, 25, 7, 40];

    // `thread::scope` sabe que as threads acabam antes do escopo: dá para
    // emprestar `precos` sem mover nem clonar o vetor.
    let (primeira, segunda) = thread::scope(|s| {
        let a = s.spawn(|| precos[..2].iter().sum::<i32>());
        let b = s.spawn(|| precos[2..].iter().sum::<i32>());
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("escopo: {primeira} + {segunda} = {}", primeira + segunda);

    // `thread::spawn` exige `'static`: aqui a closure MOVE o vetor para a
    // thread. O `join` devolve `Result<T, Box<dyn Any>>`.
    let handle = thread::spawn(move || precos.iter().sum::<i32>());
    let total = handle.join().unwrap();
    println!("spawn + join (move): {total}");
}
