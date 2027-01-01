// TODO: crie o wrapper seguro sobre a biblioteca C local.
//
// Tarefas:
// 1. Escreva `native/armazem_nativo.c` com armazem_crc32c,
//    armazem_rle_comprimir e armazem_rle_descomprimir.
// 2. Em build.rs, compile o arquivo com `cc::Build` e registre
//    `cargo:rerun-if-changed`.
// 3. Declare as funções em `unsafe extern "C"` e crie `ErroFfi` com
//    TamanhoDemasiado, DadosInvalidos e FalhaNativa.
// 4. Implemente crc32c, comprimir e descomprimir com
//    `#![deny(unsafe_op_in_unsafe_fn)]`, limite de 16 MiB e pior caso
//    len + ceil(len/128) + 2 para a saída.
// 5. Teste o CRC conhecido, ida e volta da compressão, fluxo inválido e limite.
// 6. Compile com:
//      cc -c nativo.c -o /tmp/nativo.o
//      ar rcs /tmp/libarmazem_nativo.a /tmp/nativo.o
//      rustc --edition 2024 --test passo-1-ffi-c-inicial.rs \
//          -L native=/tmp -l static=armazem_nativo -o /tmp/passo1

#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code, unused_variables)]

use std::fmt;

const MAX_ORIGINAL: usize = 16 * 1024 * 1024;

// TODO: declare aqui as funções de `nativo.c` em `unsafe extern "C"`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroFfi {
    TamanhoDemasiado { max: usize, recebido: usize },
    DadosInvalidos,
    FalhaNativa,
}

impl fmt::Display for ErroFfi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TamanhoDemasiado { max, recebido } => {
                write!(f, "tamanho {recebido} excede {max} bytes")
            }
            Self::DadosInvalidos => write!(f, "dados comprimidos inválidos"),
            Self::FalhaNativa => write!(f, "a biblioteca nativa recusou a operação"),
        }
    }
}

impl std::error::Error for ErroFfi {}

#[must_use]
pub fn crc32c(dados: &[u8]) -> u32 {
    todo!("chamar armazem_crc32c com ponteiro e tamanho válidos")
}

fn limite_rle(tamanho: usize) -> Option<usize> {
    todo!("calcular o pior caso da saída RLE")
}

/// # Errors
/// Retorna `TamanhoDemasiado` acima de 16 MiB ou `FalhaNativa` se C falhar.
pub fn comprimir(dados: &[u8]) -> Result<Vec<u8>, ErroFfi> {
    todo!("validar tamanho, alocar saída e chamar armazem_rle_comprimir")
}

/// # Errors
/// Retorna `TamanhoDemasiado` acima de 16 MiB ou `DadosInvalidos` quando o
/// fluxo é inválido ou não produz exatamente `tamanho_original` bytes.
pub fn descomprimir(comprimido: &[u8], tamanho_original: usize) -> Result<Vec<u8>, ErroFfi> {
    todo!("validar tamanho, alocar saída e chamar armazem_rle_descomprimir")
}
