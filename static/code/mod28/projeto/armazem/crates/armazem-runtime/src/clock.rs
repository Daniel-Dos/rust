//! Fonte de tempo do runtime.
//!
//! `RelogioReal` usa `Instant::now()`. `RelogioManual` é para testes: o tempo
//! só avança quando o teste chama `avancar`, e o reator nunca bloqueia em
//! `poll` quando há timers.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::reactor::bloquear;

/// Fonte de tempo compartilhada pelo reator e pelos futures de timer.
pub trait Relogio: Send + Sync {
    /// Instante atual do relógio.
    fn agora(&self) -> Instant;

    /// Limita quanto tempo o reator pode bloquear esperando eventos.
    ///
    /// O relógio real devolve a duração pedida; o manual devolve zero para que
    /// o teste controle o avanço do tempo.
    fn limitar_espera(&self, duracao: Duration) -> Duration;
}

/// Relógio apoiado em `std::time::Instant`.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelogioReal;

impl Relogio for RelogioReal {
    fn agora(&self) -> Instant {
        Instant::now()
    }

    fn limitar_espera(&self, duracao: Duration) -> Duration {
        duracao
    }
}

/// Relógio controlado manualmente por testes.
#[derive(Debug)]
pub struct RelogioManual {
    agora: Mutex<Instant>,
}

impl RelogioManual {
    /// Cria um relógio parado no instante atual.
    #[must_use]
    pub fn novo() -> Self {
        Self {
            agora: Mutex::new(Instant::now()),
        }
    }

    /// Avança o relógio em `duracao`.
    pub fn avancar(&self, duracao: Duration) {
        let mut agora = bloquear(&self.agora);
        *agora += duracao;
    }
}

impl Relogio for RelogioManual {
    fn agora(&self) -> Instant {
        *bloquear(&self.agora)
    }

    fn limitar_espera(&self, _duracao: Duration) -> Duration {
        Duration::ZERO
    }
}
