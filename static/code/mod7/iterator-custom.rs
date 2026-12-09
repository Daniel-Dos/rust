// Um tipo próprio pode implementar Iterator e entrar no for.

struct Contador {
    atual: u32,
    limite: u32,
}

impl Contador {
    fn new(limite: u32) -> Self {
        Self { atual: 0, limite }
    }
}

impl Iterator for Contador {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.atual >= self.limite {
            return None;
        }

        self.atual += 1;
        Some(self.atual)
    }
}

fn main() {
    let soma: u32 = Contador::new(5).sum();
    println!("soma: {soma}");

    for numero in Contador::new(3) {
        print!("{numero} ");
    }
    println!();

    let quadrados: Vec<u32> = Contador::new(4).map(|numero| numero * numero).collect();
    println!("quadrados: {quadrados:?}");
}
