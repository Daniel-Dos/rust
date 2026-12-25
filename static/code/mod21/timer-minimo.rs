//! Timer mínimo: heap de deadlines com `Reverse`, aviso de quando vence e
//! coleta dos timers vencidos em um instante.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

#[derive(Default)]
struct TimerDriver {
    heap: BinaryHeap<Reverse<(Instant, u64)>>,
    proximo_id: u64,
}

impl TimerDriver {
    fn agendar(&mut self, quando: Instant) -> u64 {
        let id = self.proximo_id;
        self.proximo_id += 1;
        self.heap.push(Reverse((quando, id)));
        id
    }

    fn proximo_prazo(&self) -> Option<Instant> {
        self.heap.peek().map(|Reverse((quando, _))| *quando)
    }

    fn vencidos(&mut self, agora: Instant) -> Vec<u64> {
        let mut ids = Vec::new();
        while let Some(Reverse((quando, id))) = self.heap.peek().copied() {
            if quando > agora {
                break;
            }
            self.heap.pop();
            ids.push(id);
        }
        ids
    }
}

fn main() {
    let base = Instant::now();
    let mut driver = TimerDriver::default();
    let primeiro = driver.agendar(base + Duration::from_millis(10));
    let segundo = driver.agendar(base + Duration::from_millis(30));

    println!("proximo_em_ms={}", driver.proximo_prazo().expect("timer").saturating_duration_since(base).as_millis());
    println!("vencidos_15ms={:?}", driver.vencidos(base + Duration::from_millis(15)));
    println!("vencidos_40ms={:?}", driver.vencidos(base + Duration::from_millis(40)));
    println!("ids={primeiro},{segundo}");
}
