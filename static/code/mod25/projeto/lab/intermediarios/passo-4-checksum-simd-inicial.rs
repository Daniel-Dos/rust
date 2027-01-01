// TODO: implemente o CRC32C com SSE4.2, detecção em runtime e fallback.
//
// Tarefas:
// 1. `crc32c_escalar` delega para o baseline do passo 1.
// 2. Em `crc32c_partes_sse42` (x86_64, `#[target_feature(enable = "sse4.2")]`),
//    processe 8 bytes por vez com `_mm_crc32_u64` (u64 em little-endian) e o
//    resto com `_mm_crc32_u8`, mantendo o estado inicial !0 e final !.
// 3. `crc32c_partes_rapido` usa `is_x86_feature_detected!("sse4.2")` e cai no
//    fallback escalar quando não há SSE4.2.
// 4. `comparar_tempos` mede baseline e rápido com `mediana_ms` e devolve os
//    dois valores em milissegundos.
// 5. Teste o vetor conhecido, partes separadas, tamanhos de 0 a 512 e o
//    harness de comparação. Use `#![deny(unsafe_op_in_unsafe_fn)]`.

#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code, unused_variables)]

#[path = "passo-3-indice-soa-inicial.rs"]
pub mod base3;

use base3::base2::base as baseline;

pub fn crc32c_escalar(dados: &[u8]) -> u32 {
    todo!("delegar para o CRC do baseline")
}

pub fn crc32c_partes_rapido(partes: &[&[u8]]) -> u32 {
    todo!("detectar SSE4.2 em runtime e usar o fallback quando ausente")
}

pub fn crc32c_rapido(dados: &[u8]) -> u32 {
    todo!("delegar para crc32c_partes_rapido(&[dados])")
}

pub fn comparar_tempos(dados: &[u8], amostras: usize) -> (f64, f64) {
    todo!("medir baseline e rápido com mediana_ms")
}
