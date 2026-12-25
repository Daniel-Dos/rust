// TODO: implemente a fonte de tempo do runtime.
//
// Tarefas:
// 1. Defina `trait Relogio: Send + Sync` com `agora() -> Instant` e
//    `limitar_espera(Duration) -> Duration`.
// 2. `RelogioReal` usa `Instant::now()` e devolve a duração pedida.
// 3. `RelogioManual` guarda o instante em `Mutex<Instant>`, tem `avancar` e
//    devolve `Duration::ZERO` em `limitar_espera` para não bloquear testes.

use std::time::{Duration, Instant};

pub trait Relogio: Send + Sync {
    fn agora(&self) -> Instant;
    fn limitar_espera(&self, duracao: Duration) -> Duration;
}

pub struct RelogioReal;

pub struct RelogioManual;

impl RelogioManual {
    pub fn novo() -> Self {
        todo!("instante inicial")
    }

    pub fn avancar(&self, _duracao: Duration) {
        todo!("avançar o relógio manual")
    }
}
