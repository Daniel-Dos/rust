// TODO: implemente snapshot, compactação e recuperação do Módulo 09.
//
// Tarefas:
// 1. Reuse NoRaft/Log do passo 2 via `#[path]`.
// 2. Defina Snapshot com ultimo_indice, ultimo_termo, estado e checksum
//    (FNV-1a sobre índice, termo e pares chave=valor).
// 3. `criar_snapshot` só aceita o índice aplicado atual, copia o estado,
//    compacta o log mantendo só as entradas posteriores e avança
//    primeiro_indice.
// 4. `recuperar` valida checksum, parte do estado do snapshot (se houver),
//    reaplica apenas o sufixo do log até commit e devolve um NoRaft.
// 5. `instalar_snapshot` valida checksum, commit >= snapshot e sufixo
//    contíguo; substitui o log pelo sufixo e aplica até commit.
// 6. `planejar_transferencia` escolhe snapshot quando next_index <= último
//    snapshot e entradas caso contrário.
// 7. Teste compactação, snapshot fora do aplicado, recuperação, checksum
//    inválido, seguidor atrasado, sufixo descontíguo e escolha da
//    transferência.

#![allow(dead_code, unused_variables)]

#[path = "passo-2-eleicao-termos-inicial.rs"]
pub mod base2;

use base2::base::{Comando, Entrada, Log};
use base2::NoRaft;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    pub ultimo_indice: u64,
    pub ultimo_termo: u64,
    pub estado: BTreeMap<String, String>,
    pub checksum: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroSnapshot {
    IndiceForaDoAplicado { indice: u64, aplicado: u64 },
    ChecksumInvalido,
    CommitMenorQueSnapshot { commit: u64, snapshot: u64 },
    SufixoInvalido { esperado: u64, recebido: Option<u64> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transferencia {
    EnviarSnapshot { indice: u64, entradas_sufixo: usize },
    EnviarEntradas { quantidade: usize },
}

pub fn checksum_snapshot(snapshot: &Snapshot) -> u64 {
    todo!("FNV-1a sobre índice, termo e estado ordenado")
}

pub fn verificar_snapshot(snapshot: &Snapshot) -> Result<(), ErroSnapshot> {
    todo!("recalcular checksum e comparar")
}

pub fn criar_snapshot(no: &mut NoRaft, indice: u64) -> Result<Snapshot, ErroSnapshot> {
    todo!("exigir indice == applied_index, copiar estado e compactar log")
}

pub fn recuperar(
    id: usize,
    snapshot: Option<Snapshot>,
    log: Log,
    commit: u64,
) -> Result<NoRaft, ErroSnapshot> {
    todo!("validar snapshot e reaplicar o sufixo até commit")
}

pub fn instalar_snapshot(
    no: &mut NoRaft,
    snapshot: Snapshot,
    sufixo: Vec<Entrada>,
    commit: u64,
) -> Result<(), ErroSnapshot> {
    todo!("validar snapshot, commit e contiguidade do sufixo; instalar e aplicar")
}

pub fn planejar_transferencia(
    next_index: u64,
    ultimo_snapshot: u64,
    ultimo_log: u64,
) -> Transferencia {
    todo!("usar snapshot se next_index <= ultimo_snapshot, senão entradas")
}
