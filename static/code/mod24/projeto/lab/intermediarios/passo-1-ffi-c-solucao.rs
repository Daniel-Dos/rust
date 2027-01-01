//! Passo 1 do laboratório do Módulo 06: wrapper seguro sobre a biblioteca C
//! local `nativo.c` (CRC32C e RLE).
//!
//! Compile a C junto com este arquivo:
//!   cc -c nativo.c -o /tmp/nativo.o
//!   ar rcs /tmp/libarmazem_nativo.a /tmp/nativo.o
//!   rustc --edition 2024 --test passo-1-ffi-c-solucao.rs \
//!       -L native=/tmp -l static=armazem_nativo -o /tmp/passo1
#![deny(unsafe_op_in_unsafe_fn)]

use std::fmt;

const MAX_ORIGINAL: usize = 16 * 1024 * 1024;

unsafe extern "C" {
    fn armazem_crc32c(dados: *const u8, tamanho: usize) -> u32;
    fn armazem_rle_comprimir(
        entrada: *const u8,
        tam_entrada: usize,
        saida: *mut u8,
        cap_saida: usize,
    ) -> isize;
    fn armazem_rle_descomprimir(
        entrada: *const u8,
        tam_entrada: usize,
        saida: *mut u8,
        cap_saida: usize,
    ) -> isize;
}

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
    // SAFETY: o slice fornece ponteiro válido para `len` bytes durante a
    // chamada; C não guarda o ponteiro.
    unsafe { armazem_crc32c(dados.as_ptr(), dados.len()) }
}

fn limite_rle(tamanho: usize) -> Option<usize> {
    tamanho.checked_add(tamanho.div_ceil(128))?.checked_add(2)
}

/// # Errors
/// Retorna `TamanhoDemasiado` acima de 16 MiB ou `FalhaNativa` se C falhar.
pub fn comprimir(dados: &[u8]) -> Result<Vec<u8>, ErroFfi> {
    if dados.len() > MAX_ORIGINAL {
        return Err(ErroFfi::TamanhoDemasiado {
            max: MAX_ORIGINAL,
            recebido: dados.len(),
        });
    }
    let limite = limite_rle(dados.len()).ok_or(ErroFfi::FalhaNativa)?;
    let mut saida = vec![0u8; limite];
    // SAFETY: os dois buffers têm os tamanhos informados; a saída cobre o pior
    // caso da compressão; C não guarda ponteiros.
    let escrito = unsafe {
        armazem_rle_comprimir(
            dados.as_ptr(),
            dados.len(),
            saida.as_mut_ptr(),
            saida.len(),
        )
    };
    if escrito < 0 || escrito as usize > saida.len() {
        return Err(ErroFfi::FalhaNativa);
    }
    saida.truncate(escrito as usize);
    Ok(saida)
}

/// # Errors
/// Retorna `TamanhoDemasiado` acima de 16 MiB ou `DadosInvalidos` quando o
/// fluxo é inválido ou não produz exatamente `tamanho_original` bytes.
pub fn descomprimir(comprimido: &[u8], tamanho_original: usize) -> Result<Vec<u8>, ErroFfi> {
    if tamanho_original > MAX_ORIGINAL {
        return Err(ErroFfi::TamanhoDemasiado {
            max: MAX_ORIGINAL,
            recebido: tamanho_original,
        });
    }
    let mut saida = vec![0u8; tamanho_original];
    // SAFETY: entrada e saída são válidas pelos tamanhos passados; C não
    // guarda ponteiros depois de retornar.
    let escrito = unsafe {
        armazem_rle_descomprimir(
            comprimido.as_ptr(),
            comprimido.len(),
            saida.as_mut_ptr(),
            saida.len(),
        )
    };
    if escrito < 0 || escrito as usize != tamanho_original {
        return Err(ErroFfi::DadosInvalidos);
    }
    Ok(saida)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn crc32c_conhecido() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }

    #[test]
    fn compressao_ida_e_volta() {
        for caso in [
            b"".as_slice(),
            b"a",
            b"aaaaabbbccccccccccccddd",
            b"sem repeticao 0123456789",
            &[0u8; 300],
        ] {
            let comprimido = comprimir(caso).expect("comprimir");
            let volta = descomprimir(&comprimido, caso.len()).expect("descomprimir");
            assert_eq!(volta.as_slice(), caso);
        }
    }

    #[test]
    fn dados_corrompidos_sao_rejeitados() {
        assert_eq!(descomprimir(&[0x82, b'a'], 2), Err(ErroFfi::DadosInvalidos));
        assert_eq!(descomprimir(&[0x82], 3), Err(ErroFfi::DadosInvalidos));
    }

    #[test]
    fn limite_de_entrada() {
        assert!(comprimir(&vec![0u8; MAX_ORIGINAL + 1]).is_err());
        assert!(descomprimir(&[], MAX_ORIGINAL + 1).is_err());
    }
}
