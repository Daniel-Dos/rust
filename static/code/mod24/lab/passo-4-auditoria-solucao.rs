//! Passo 4 do laboratório do Módulo 06: auditoria e testes de robustez.
//!
//! Confere que o CRC da biblioteca C concorda com o CRC em Rust, que todo
//! corte da cauda é tratado como truncamento e que a API segura de mmap não
//! deixa passar corrupção no meio do segmento.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use armazem_mmap::{ErroMapa, SegmentoMapeado};
use armazem_wal::{ErroWal, Lsn, Registro, codificar};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn arquivo_temporario(nome: &str, bytes: &[u8]) -> PathBuf {
    let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let caminho = std::env::temp_dir().join(format!(
        "armazem-m06-{}-{id}-{nome}",
        std::process::id()
    ));
    fs::write(&caminho, bytes).expect("grava temporário");
    caminho
}

fn dois_registros() -> Vec<u8> {
    let mut bytes = codificar(&Registro::Put {
        lsn: Lsn::novo(1),
        chave: b"sku-1".to_vec(),
        valor: b"abc".to_vec(),
    });
    bytes.extend_from_slice(&codificar(&Registro::Delete {
        lsn: Lsn::novo(2),
        chave: b"sku-1".to_vec(),
    }));
    bytes
}

#[test]
fn crc_da_biblioteca_c_bate_com_o_do_wal() {
    for tamanho in [0usize, 1, 7, 15, 64, 255] {
        let dados: Vec<u8> = (0..tamanho)
            .map(|indice| (indice as u8).wrapping_mul(37).wrapping_add(11))
            .collect();
        assert_eq!(armazem_ffi::crc32c(&dados), armazem_wal::crc32c(&dados));
    }
}

#[test]
fn corte_em_qualquer_byte_da_cauda_e_truncamento() {
    let bytes = dois_registros();
    let primeiro_fim = codificar(&Registro::Put {
        lsn: Lsn::novo(1),
        chave: b"sku-1".to_vec(),
        valor: b"abc".to_vec(),
    })
    .len();

    for corte in 0..bytes.len() {
        let caminho = arquivo_temporario(&format!("corte-{corte}.log"), &bytes[..corte]);
        let segmento = SegmentoMapeado::abrir(&caminho).expect("corte aceito");
        let (esperados, truncada) = if corte == 0 {
            (0, false)
        } else if corte < primeiro_fim {
            (0, true)
        } else if corte == primeiro_fim {
            (1, false)
        } else if corte < bytes.len() {
            (1, true)
        } else {
            (2, false)
        };
        assert_eq!(segmento.registros().len(), esperados, "corte {corte}");
        assert_eq!(segmento.cauda_truncada(), truncada, "corte {corte}");
        let _ = fs::remove_file(caminho);
    }
}

#[test]
fn byte_alterado_no_payload_falha_na_abertura() {
    let original = dois_registros();
    // Posições no payload do segundo registro e no CRC do primeiro.
    for posicao in [25usize, 34, original.len() - 3] {
        let mut bytes = original.clone();
        bytes[posicao] ^= 0x01;
        let caminho = arquivo_temporario(&format!("corrompe-{posicao}.log"), &bytes);
        let erro = SegmentoMapeado::abrir(&caminho)
            .err()
            .expect("corrupção detectada");
        assert!(
            matches!(erro, ErroMapa::Wal(ErroWal::Corrupcao { .. })),
            "posição {posicao}: {erro}"
        );
        let _ = fs::remove_file(caminho);
    }
}
