//! Snapshot e compactação do log para Raft.

use crate::log::{Entrada, Log};
use crate::raft::NoRaft;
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
    IndiceForaDoAplicado {
        indice: u64,
        aplicado: u64,
    },
    ChecksumInvalido,
    CommitMenorQueSnapshot {
        commit: u64,
        snapshot: u64,
    },
    SufixoInvalido {
        esperado: u64,
        recebido: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transferencia {
    EnviarSnapshot { indice: u64, entradas_sufixo: usize },
    EnviarEntradas { quantidade: usize },
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[must_use]
pub fn checksum_snapshot(snapshot: &Snapshot) -> u64 {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&snapshot.ultimo_indice.to_be_bytes());
    bytes.extend_from_slice(&snapshot.ultimo_termo.to_be_bytes());
    for (chave, valor) in &snapshot.estado {
        bytes.extend_from_slice(chave.as_bytes());
        bytes.push(b'=');
        bytes.extend_from_slice(valor.as_bytes());
        bytes.push(b';');
    }
    fnv1a(&bytes)
}

/// # Errors
/// Devolve `ChecksumInvalido` se o conteúdo não bate com o checksum.
pub fn verificar_snapshot(snapshot: &Snapshot) -> Result<(), ErroSnapshot> {
    if snapshot.checksum != checksum_snapshot(snapshot) {
        Err(ErroSnapshot::ChecksumInvalido)
    } else {
        Ok(())
    }
}

/// # Errors
/// Devolve `IndiceForaDoAplicado` se o índice não é o applied atual.
pub fn criar_snapshot(no: &mut NoRaft, indice: u64) -> Result<Snapshot, ErroSnapshot> {
    if indice != no.log.applied_index {
        return Err(ErroSnapshot::IndiceForaDoAplicado {
            indice,
            aplicado: no.log.applied_index,
        });
    }
    let ultimo_termo = no.log.entrada(indice).map(|e| e.termo).unwrap_or(0);
    let mut snapshot = Snapshot {
        ultimo_indice: indice,
        ultimo_termo,
        estado: no.estado_maquina.clone(),
        checksum: 0,
    };
    snapshot.checksum = checksum_snapshot(&snapshot);
    no.log.entradas.retain(|e| e.indice > indice);
    no.log.primeiro_indice = indice + 1;
    Ok(snapshot)
}

/// # Errors
/// Valida o snapshot e o commit antes de reconstruir o nó.
pub fn recuperar(
    id: usize,
    snapshot: Option<Snapshot>,
    mut log: Log,
    commit: u64,
) -> Result<NoRaft, ErroSnapshot> {
    let mut no = NoRaft::novo(id);
    let mut indice_snapshot = 0;
    if let Some(snapshot) = snapshot {
        verificar_snapshot(&snapshot)?;
        if commit < snapshot.ultimo_indice {
            return Err(ErroSnapshot::CommitMenorQueSnapshot {
                commit,
                snapshot: snapshot.ultimo_indice,
            });
        }
        no.estado_maquina = snapshot.estado;
        indice_snapshot = snapshot.ultimo_indice;
        log.entradas.retain(|e| e.indice > snapshot.ultimo_indice);
    }
    no.log = log;
    no.log.applied_index = indice_snapshot;
    no.log.primeiro_indice = indice_snapshot + 1;
    no.log.commit_index = commit;
    no.log.aplicar_ate(commit, &mut no.estado_maquina);
    Ok(no)
}

/// # Errors
/// Valida checksum, commit e contiguidade do sufixo antes de instalar.
pub fn instalar_snapshot(
    no: &mut NoRaft,
    snapshot: Snapshot,
    sufixo: Vec<Entrada>,
    commit: u64,
) -> Result<(), ErroSnapshot> {
    verificar_snapshot(&snapshot)?;
    if commit < snapshot.ultimo_indice {
        return Err(ErroSnapshot::CommitMenorQueSnapshot {
            commit,
            snapshot: snapshot.ultimo_indice,
        });
    }
    let esperado = snapshot.ultimo_indice + 1;
    if !sufixo.is_empty() && sufixo[0].indice != esperado {
        return Err(ErroSnapshot::SufixoInvalido {
            esperado,
            recebido: sufixo.first().map(|e| e.indice),
        });
    }
    no.estado_maquina = snapshot.estado;
    no.log = Log {
        entradas: sufixo,
        commit_index: commit,
        applied_index: snapshot.ultimo_indice,
        primeiro_indice: esperado,
    };
    let commit = no.log.commit_index;
    no.log.aplicar_ate(commit, &mut no.estado_maquina);
    Ok(())
}

#[must_use]
pub fn planejar_transferencia(
    next_index: u64,
    ultimo_snapshot: u64,
    ultimo_log: u64,
) -> Transferencia {
    if next_index <= ultimo_snapshot {
        Transferencia::EnviarSnapshot {
            indice: ultimo_snapshot,
            entradas_sufixo: ultimo_log.saturating_sub(ultimo_snapshot) as usize,
        }
    } else {
        Transferencia::EnviarEntradas {
            quantidade: ultimo_log.saturating_sub(next_index - 1) as usize,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn snapshot_compacta_e_recupera() {
        let mut no = NoRaft::novo(0);
        for i in 1..=3u64 {
            no.log.anexar(
                crate::log::Comando::Inserir {
                    chave: format!("k{i}"),
                    valor: format!("v{i}"),
                },
                i,
            );
        }
        no.log.commit_index = 3;
        no.log.aplicar_ate(3, &mut no.estado_maquina);
        let snap = criar_snapshot(&mut no, 3).unwrap();
        for i in 4..=6u64 {
            no.log.anexar(
                crate::log::Comando::Inserir {
                    chave: format!("k{i}"),
                    valor: format!("v{i}"),
                },
                i,
            );
        }
        no.log.commit_index = 6;
        no.log.aplicar_ate(6, &mut no.estado_maquina);
        let recuperado = recuperar(0, Some(snap), no.log.clone(), 6).unwrap();
        assert_eq!(recuperado.estado_maquina, no.estado_maquina);
        assert_eq!(recuperado.log.applied_index, 6);
        assert_eq!(recuperado.log.primeiro_indice, 4);
    }
}
