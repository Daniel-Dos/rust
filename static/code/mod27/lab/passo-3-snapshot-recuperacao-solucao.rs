//! Passo 3 do laboratório do Módulo 09: snapshot, compactação do log e
//! recuperação de um nó.
//!
//! Rode com `rustc --edition 2024 --test passo-3-snapshot-recuperacao-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-2-eleicao-termos-solucao.rs"]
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

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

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

pub fn verificar_snapshot(snapshot: &Snapshot) -> Result<(), ErroSnapshot> {
    if snapshot.checksum != checksum_snapshot(snapshot) {
        Err(ErroSnapshot::ChecksumInvalido)
    } else {
        Ok(())
    }
}

pub fn criar_snapshot(no: &mut NoRaft, indice: u64) -> Result<Snapshot, ErroSnapshot> {
    if indice != no.log.applied_index {
        return Err(ErroSnapshot::IndiceForaDoAplicado {
            indice,
            aplicado: no.log.applied_index,
        });
    }
    let ultimo_termo = no
        .log
        .entrada(indice)
        .map(|e| e.termo)
        .unwrap_or(0);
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
    let commit = no.log.commit_index;
    no.log.aplicar_ate(commit, &mut no.estado_maquina);
    Ok(no)
}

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

/// Decide se o líder envia um snapshot ou apenas entradas para um seguidor
/// cujo `next_index` conhecemos.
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

fn comando(chave: &str, valor: &str) -> Comando {
    Comando::Inserir {
        chave: chave.to_owned(),
        valor: valor.to_owned(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn no_com_seis_entradas() -> (NoRaft, Snapshot) {
        let mut no = NoRaft::novo(0);
        for i in 1..=3u64 {
            no.log.anexar(comando(&format!("k{i}"), &format!("v{i}")), i);
        }
        no.log.commit_index = 3;
        no.log.aplicar_ate(3, &mut no.estado_maquina);
        let snapshot = criar_snapshot(&mut no, 3).unwrap();
        for i in 4..=6u64 {
            no.log.anexar(comando(&format!("k{i}"), &format!("v{i}")), i);
        }
        no.log.commit_index = 6;
        no.log.aplicar_ate(6, &mut no.estado_maquina);
        (no, snapshot)
    }

    #[test]
    fn snapshot_compacta_log_e_preserva_estado() {
        let (no, snapshot) = no_com_seis_entradas();
        assert_eq!(snapshot.ultimo_indice, 3);
        assert_eq!(snapshot.estado.len(), 3);
        assert_eq!(no.log.primeiro_indice, 4);
        assert_eq!(no.log.entradas.len(), 3);
        assert_eq!(no.log.entradas[0].indice, 4);
        assert_eq!(no.log.applied_index, 6);
        assert_eq!(no.estado_maquina.len(), 6);
        assert!(verificar_snapshot(&snapshot).is_ok());
    }

    #[test]
    fn snapshot_recusa_indice_diferente_do_aplicado() {
        let mut no = NoRaft::novo(0);
        no.log.anexar(comando("a", "1"), 1);
        no.log.commit_index = 1;
        no.log.aplicar_ate(1, &mut no.estado_maquina);
        assert_eq!(
            criar_snapshot(&mut no, 2),
            Err(ErroSnapshot::IndiceForaDoAplicado {
                indice: 2,
                aplicado: 1
            })
        );
    }

    #[test]
    fn recuperacao_reconstroi_estado_a_partir_de_snapshot_e_log() {
        let (no, snapshot) = no_com_seis_entradas();
        let suf = no.log.clone();
        let recuperado = recuperar(0, Some(snapshot), suf, 6).unwrap();
        assert_eq!(recuperado.estado_maquina, no.estado_maquina);
        assert_eq!(recuperado.log.applied_index, 6);
        assert_eq!(recuperado.log.primeiro_indice, 4);
        assert_eq!(recuperado.log.entradas.len(), 3);
    }

    #[test]
    fn checksum_invalido_falha_na_recuperacao() {
        let (_, mut snapshot) = no_com_seis_entradas();
        snapshot.checksum ^= 1;
        assert!(matches!(
            recuperar(0, Some(snapshot), Log::default(), 6),
            Err(ErroSnapshot::ChecksumInvalido)
        ));
    }

    #[test]
    fn seguidor_atrasado_instala_snapshot_e_sufixo() {
        let (lider, snapshot) = no_com_seis_entradas();
        let mut seguidor = NoRaft::novo(1);
        seguidor.log.anexar(comando("k1", "v1"), 1);
        seguidor.log.anexar(comando("k2", "v2"), 2);
        seguidor.log.commit_index = 2;
        seguidor.log.aplicar_ate(2, &mut seguidor.estado_maquina);
        instalar_snapshot(&mut seguidor, snapshot, lider.log.entradas.clone(), 6).unwrap();
        assert_eq!(seguidor.log.applied_index, 6);
        assert_eq!(seguidor.log.primeiro_indice, 4);
        assert_eq!(seguidor.estado_maquina, lider.estado_maquina);
    }

    #[test]
    fn sufixo_descontiguo_e_rejeitado() {
        let (_, snapshot) = no_com_seis_entradas();
        let mut seguidor = NoRaft::novo(1);
        let entrada = Entrada {
            indice: 9,
            termo: 9,
            comando: comando("x", "y"),
        };
        assert_eq!(
            instalar_snapshot(&mut seguidor, snapshot, vec![entrada], 9),
            Err(ErroSnapshot::SufixoInvalido {
                esperado: 4,
                recebido: Some(9)
            })
        );
    }

    #[test]
    fn lider_escolhe_snapshot_para_seguidor_muito_atrasado() {
        assert_eq!(
            planejar_transferencia(2, 4, 6),
            Transferencia::EnviarSnapshot {
                indice: 4,
                entradas_sufixo: 2
            }
        );
        assert_eq!(
            planejar_transferencia(5, 4, 6),
            Transferencia::EnviarEntradas { quantidade: 2 }
        );
        assert_eq!(
            planejar_transferencia(4, 4, 6),
            Transferencia::EnviarSnapshot {
                indice: 4,
                entradas_sufixo: 2
            }
        );
    }

    #[test]
    fn recuperar_sem_snapshot_replaya_log_inteiro() {
        let mut log = Log::default();
        for i in 1..=3u64 {
            log.anexar(comando(&format!("k{i}"), &format!("v{i}")), i);
        }
        let no = recuperar(0, None, log, 3).unwrap();
        assert_eq!(no.log.applied_index, 3);
        assert_eq!(no.estado_maquina.len(), 3);
    }
}
