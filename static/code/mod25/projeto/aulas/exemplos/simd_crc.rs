//! CRC32C com detecção de SSE4.2 em runtime e fallback escalar.
//!
//! O CRC32C usa o polinômio Castagnoli (0x1EDC6F41, refletido 0x82F63B78).
//! A instrução `crc32q` (SSE4.2) calcula exatamente esse CRC; o fallback usa
//! uma tabela de 256 entradas. Rode com `rustc --edition 2024 simd_crc.rs`.

const POLINOMIO: u32 = 0x82F6_3B78;

const TABELA: [u32; 256] = gerar_tabela();

const fn gerar_tabela() -> [u32; 256] {
    let mut tabela = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut valor = i as u32;
        let mut bit = 0;
        while bit < 8 {
            valor = if valor & 1 != 0 {
                POLINOMIO ^ (valor >> 1)
            } else {
                valor >> 1
            };
            bit += 1;
        }
        tabela[i] = valor;
        i += 1;
    }
    tabela
}

/// Fallback portátil, sempre correto em qualquer arquitetura.
pub fn crc32c_escalar(dados: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in dados {
        let indice = ((crc as u8) ^ byte) as usize;
        crc = TABELA[indice] ^ (crc >> 8);
    }
    !crc
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn crc32c_sse42(dados: &[u8]) -> u32 {
    use std::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};

    let mut crc = !0u64;
    let mut blocos = dados.chunks_exact(8);
    for bloco in blocos.by_ref() {
        let valor = u64::from_le_bytes(bloco.try_into().expect("8 bytes"));
        crc = _mm_crc32_u64(crc, valor);
    }
    for &byte in blocos.remainder() {
        crc = _mm_crc32_u8(crc as u32, byte) as u64;
    }
    !(crc as u32)
}

/// Escolhe a implementação em runtime: nada de `#[cfg]` fixo nem de assumir
/// que o binário só roda na CPU de quem compilou.
pub fn crc32c(dados: &[u8]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("sse4.2") {
            // SAFETY: a checagem dinâmica acabou de confirmar SSE4.2.
            return unsafe { crc32c_sse42(dados) };
        }
    }
    crc32c_escalar(dados)
}

fn main() {
    assert_eq!(crc32c(&[]), 0);
    assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    assert_eq!(crc32c_escalar(b"123456789"), 0xE306_9283);

    let dados: Vec<u8> = (0..1024).map(|i| (i * 31) as u8).collect();
    assert_eq!(crc32c(&dados), crc32c_escalar(&dados));

    #[cfg(target_arch = "x86_64")]
    let hardware = std::arch::is_x86_feature_detected!("sse4.2");
    #[cfg(not(target_arch = "x86_64"))]
    let hardware = false;

    println!("crc32c(\"123456789\") = {:#010x}", crc32c(b"123456789"));
    println!("SSE4.2 detectado: {hardware}");
    println!("crc32c(1024 bytes) = {:#010x}", crc32c(&dados));
    println!("conferido com o fallback escalar: true");
}
