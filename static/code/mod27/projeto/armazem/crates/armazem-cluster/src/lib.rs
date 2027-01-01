//! Coordenação de cluster para o `armazem`: log replicado, Raft didático,
//! snapshot/compactação e consistent hashing.
//!
//! O crate é autossuficiente: os testes não abrem sockets nem usam `sleep`.

pub mod anel;
pub mod distribuido;
pub mod log;
pub mod raft;
pub mod snapshot;

pub use anel::{Anel, Migracao, planejar_rebalanceamento};
pub use distribuido::{
    EfeitoAplicacao, MensagemRaft, NoDistribuido, Resultado, codificar_comando, codificar_mensagem,
    codificar_snapshot, decodificar_comando, decodificar_mensagem, decodificar_snapshot,
};
pub use log::{Comando, Entrada, Log, NOS, QUORUM};
pub use raft::{ClusterRaft, ErroRaft, Estado, NoRaft};
pub use snapshot::{
    ErroSnapshot, Snapshot, Transferencia, checksum_snapshot, criar_snapshot, instalar_snapshot,
    planejar_transferencia, recuperar, verificar_snapshot,
};
