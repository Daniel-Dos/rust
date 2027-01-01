// TODO: simule queda, verifique o diretório e rejeite corrupção.
//
// Tarefas:
// 1. Modele `DiscoSimulado` com cache, persistido, contadores de write e
//    fsync e injeção de falha depois de uma chamada escolhida.
// 2. `gravar_confirmado` faz write e depois fsync; queda antes do fsync perde
//    o último registro e queda depois do fsync o preserva.
// 3. Implemente `verificar(dir)` sem escrita: valide snapshot, percorra
//    segmentos em ordem, rejeite truncamento fora do último e conte registros.
// 4. Teste queda antes e depois do fsync, corrupção no meio com
//    ErroVerificacao::Corrupcao e cauda truncada aceita só no último.
// 5. No workspace, ligue o store ao armazem-server, exponha `verificar` na CLI
//    e rode `cargo test --workspace`.

#![allow(dead_code, unused_variables)]

#[path = "passo-3-snapshot-inicial.rs"]
mod base3;

use std::fs;
use std::path::Path;

use base3::base::wal::{self, ErroWal, Lsn, Registro};

pub struct DiscoSimulado {
    cache: Vec<u8>,
    persistido: Vec<u8>,
    escritas: usize,
    fsyncs: usize,
    falhar_apos_write: Option<usize>,
    falhar_apos_fsync: Option<usize>,
}

impl DiscoSimulado {
    pub fn novo() -> Self {
        todo!("iniciar cache e disco persistido vazios e contadores zerados")
    }

    pub fn falhar_apos_write(mut self, n: usize) -> Self {
        todo!("configurar queda depois da n-ésima escrita")
    }

    pub fn falhar_apos_fsync(mut self, n: usize) -> Self {
        todo!("configurar queda depois do n-ésimo fsync")
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        todo!("acrescentar ao cache e disparar falha configurada")
    }

    pub fn fsync(&mut self) -> Result<(), &'static str> {
        todo!("copiar cache para persistido e disparar falha configurada")
    }

    /// O que um processo novo enxerga ao reabrir o log.
    pub fn registros_apos_reinicio(&self) -> Result<Vec<Registro>, ErroWal> {
        todo!("ler somente os bytes persistidos")
    }
}

pub fn gravar_confirmado(
    disco: &mut DiscoSimulado,
    lsn: u64,
    chave: &[u8],
    valor: &[u8],
) -> Result<(), &'static str> {
    todo!("codificar Put, escrever no cache e chamar fsync")
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroVerificacao {
    Io(String),
    Corrupcao(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Relatorio {
    pub ultimo_lsn: Lsn,
    pub registros: usize,
    pub segmentos: usize,
    pub tem_snapshot: bool,
    pub cauda_truncada: bool,
}

/// Verifica snapshot e segmentos sem alterar o diretório.
pub fn verificar(dir: &Path) -> Result<Relatorio, ErroVerificacao> {
    todo!("validar snapshot e segmentos sem escrever no diretório")
}
