//! Passo 4 do laboratório do Módulo 07: CRC32C com SSE4.2, detecção em
//! runtime e fallback escalar, comparado ao baseline do passo 1.
//!
//! Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-4-checksum-simd-solucao.rs`.

#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

#[path = "passo-3-indice-soa-solucao.rs"]
pub mod base3;

use base3::base2::base as baseline;

/// Fallback portátil: a mesma tabela byte a byte do baseline.
pub fn crc32c_escalar(dados: &[u8]) -> u32 {
    baseline::crc32c(dados)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn crc32c_partes_sse42(partes: &[&[u8]]) -> u32 {
    use std::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};

    let mut crc = !0u64;
    for parte in partes {
        let mut blocos = parte.chunks_exact(8);
        for bloco in blocos.by_ref() {
            let valor = u64::from_le_bytes(bloco.try_into().expect("8 bytes"));
            crc = _mm_crc32_u64(crc, valor);
        }
        for &byte in blocos.remainder() {
            crc = _mm_crc32_u8(crc as u32, byte) as u64;
        }
    }
    !(crc as u32)
}

/// CRC32C de partes concatenadas com escolha em runtime.
pub fn crc32c_partes_rapido(partes: &[&[u8]]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("sse4.2") {
            // SAFETY: a detecção em runtime confirma que a CPU suporta SSE4.2;
            // a função só executa instruções de CRC em registradores.
            return unsafe { crc32c_partes_sse42(partes) };
        }
    }
    baseline::crc32c_partes(partes)
}

pub fn crc32c_rapido(dados: &[u8]) -> u32 {
    crc32c_partes_rapido(&[dados])
}

/// Mede só o CRC do buffer nas duas implementações; o teste não depende do
/// valor exato do tempo, apenas confere que os dois lados terminam.
pub fn comparar_tempos(dados: &[u8], amostras: usize) -> (f64, f64) {
    let baseline_ms = baseline::mediana_ms(|| baseline::crc32c(dados) as usize, amostras);
    let rapido_ms = baseline::mediana_ms(|| crc32c_rapido(dados) as usize, amostras);
    (baseline_ms, rapido_ms)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn crc_sse42_bate_com_o_vetor_conhecido() {
        assert_eq!(crc32c_rapido(b"123456789"), 0xE306_9283);
        assert_eq!(crc32c_escalar(b"123456789"), 0xE306_9283);
        assert_eq!(
            crc32c_partes_rapido(&[b"1234", b"56789"]),
            0xE306_9283
        );
    }

    #[test]
    fn crc_rapido_acompanha_o_baseline_em_varios_tamanhos() {
        let dados: Vec<u8> = (0..4096).map(|i| (i * 53 + 7) as u8).collect();
        for tamanho in 0..=512 {
            assert_eq!(
                crc32c_rapido(&dados[..tamanho]),
                baseline::crc32c(&dados[..tamanho]),
                "tamanho {tamanho}"
            );
        }
        assert_eq!(crc32c_rapido(&dados), baseline::crc32c(&dados));
    }

    #[test]
    fn partes_do_cabecalho_e_do_payload_batem_com_a_concatenacao() {
        let cabecalho = b"cabecalho-de-16";
        let payload = b"payload com varios bytes para o crc";
        let mut junto = Vec::new();
        junto.extend_from_slice(cabecalho);
        junto.extend_from_slice(payload);
        assert_eq!(
            crc32c_partes_rapido(&[cabecalho, payload]),
            baseline::crc32c(&junto)
        );
    }

    #[test]
    fn comparacao_de_tempos_devolve_dois_valores_nao_negativos() {
        let dados: Vec<u8> = (0..8192).map(|i| (i * 17) as u8).collect();
        let (base, rapido) = comparar_tempos(&dados, 5);
        assert!(base >= 0.0);
        assert!(rapido >= 0.0);
    }
}
