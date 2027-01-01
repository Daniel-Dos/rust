//! Primitivas didáticas de sistemas distribuídos para o `armazem`.
//!
//! Este crate concentra o que o Módulo 08 constrói em simulação: relógios
//! manuais e lógicos, rede determinística com injeção de falhas, quórum de
//! escrita/leitura e leases com fencing tokens. Tudo roda sem `sleep` e sem
//! threads, o que torna os testes reprodutíveis.

pub mod lease;
pub mod quorum;
pub mod rede;
pub mod relogio;

pub use lease::{ArmazemFencing, EmissorLease, ErroEscrita, ErroLease, Lease};
pub use quorum::{
    ArmazemQuorum, ErroQuorum, QUORUM_ESCRITA, QUORUM_LEITURA, VersaoValor,
};
pub use rede::{CLIENTE, Envelope, InjetorFalhas, NOS, RedeSimulada};
pub use relogio::{Hlc, Lamport, RelogioManual};
