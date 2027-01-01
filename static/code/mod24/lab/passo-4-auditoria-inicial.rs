// TODO: audite o wrapper C e o leitor mapeado com testes de robustez.
//
// Tarefas:
// 1. Compare `armazem_ffi::crc32c` com `armazem_wal::crc32c` em vários
//    tamanhos (0 a 255 bytes) com dados determinísticos.
// 2. Codifique dois registros (Put e Delete) e corte o arquivo em todos os
//    bytes; confirme cauda_truncada ou fim limpo conforme a fronteira.
// 3. Alterne um byte no payload do segundo registro e no CRC do primeiro;
//    espere ErroMapa::Wal(ErroWal::Corrupcao { .. }).
// 4. Rode cargo test --workspace e demonstre o fluxo pelo CLI com --mmap.
// 5. Revise todos os blocos unsafe: cada um deve ter SAFETY e pré-condição
//    verificável.

#![allow(dead_code, unused_imports, unused_variables)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use armazem_mmap::{ErroMapa, SegmentoMapeado};
use armazem_wal::{ErroWal, Lsn, Registro, codificar};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn arquivo_temporario(nome: &str, bytes: &[u8]) -> PathBuf {
    todo!("criar arquivo temporário único com os bytes informados")
}

fn dois_registros() -> Vec<u8> {
    todo!("codificar um Put com LSN 1 e um Delete com LSN 2")
}

#[test]
fn crc_da_biblioteca_c_bate_com_o_do_wal() {
    todo!("comparar armazem_ffi::crc32c e armazem_wal::crc32c em vários tamanhos")
}

#[test]
fn corte_em_qualquer_byte_da_cauda_e_truncamento() {
    todo!("testar todos os cortes entre 0 e o tamanho total")
}

#[test]
fn byte_alterado_no_payload_falha_na_abertura() {
    todo!("alterar payload e CRC e esperar ErroMapa::Wal(ErroWal::Corrupcao)")
}
