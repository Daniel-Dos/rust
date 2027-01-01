//! Runtime assíncrono didático do `armazem`.
//!
//! A crate reúne o mínimo para rodar futures sem Tokio:
//! - [`executor::Executor`] e [`executor::Spawner`]: fila de tarefas e `block_on`;
//! - [`reactor::Reactor`]: `mio::Poll`, timers e `Sleep`/`Timeout`;
//! - [`net`]: `TcpListener` e `TcpStream` assíncronos sobre readiness;
//! - [`clock`]: relógio real e relógio manual para testes determinísticos;
//! - [`sinal`]: sinal de shutdown aguardável por `Future`.

pub mod clock;
pub mod executor;
pub mod net;
pub mod reactor;
pub mod sinal;
