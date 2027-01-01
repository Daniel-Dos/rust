//! Wrapper seguro sobre a pequena biblioteca C local (`native/armazem_nativo.c`).
//!
//! Nenhum `unsafe` escapa desta crate: as funções públicas recebem slices e
//! devolvem `Vec` ou `Result`, validam tamanhos antes de chamar C e libertam
//! os buffers no lado Rust. A biblioteca C nunca guarda ponteiros depois de
//! retornar.
#![deny(unsafe_op_in_unsafe_fn)]

use std::fmt;

/// Maior entrada aceita na compressão (16 MiB).
pub const MAX_ORIGINAL: usize = 16 * 1024 * 1024;

/// Pior caso de saída da compressão para um original de [`MAX_ORIGINAL`].
pub const MAX_COMPRIMIDO: usize = MAX_ORIGINAL + MAX_ORIGINAL / 128 + 2;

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

/// Erros da fronteira FFI já traduzidos para Rust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroFfi {
    TamanhoDemasiado { max: usize, recebido: usize },
    DadosInvalidos,
    FalhaNativa,
}

impl fmt::Display for ErroFfi {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TamanhoDemasiado { max, recebido } => {
                write!(formatter, "tamanho {recebido} excede o limite de {max} bytes")
            }
            Self::DadosInvalidos => formatter.write_str("dados comprimidos inválidos"),
            Self::FalhaNativa => formatter.write_str("a biblioteca nativa recusou a operação"),
        }
    }
}

impl std::error::Error for ErroFfi {}

/// CRC32C (Castagnoli) calculado pela biblioteca C.
#[must_use]
pub fn crc32c(dados: &[u8]) -> u32 {
    // SAFETY: `dados` aponta para `dados.len()` bytes válidos durante a
    // chamada; a função C não guarda o ponteiro e trata tamanho zero sem ler.
    unsafe { armazem_crc32c(dados.as_ptr(), dados.len()) }
}

/// Pior caso de saída da compressão RLE para `tamanho` bytes.
#[must_use]
pub fn rle_limite(tamanho: usize) -> Option<usize> {
    tamanho.checked_add(tamanho.div_ceil(128))?.checked_add(2)
}

/// Comprime com RLE usando a biblioteca C e devolve um `Vec` próprio.
///
/// # Errors
///
/// Retorna [`ErroFfi::TamanhoDemasiado`] para entradas acima de
/// [`MAX_ORIGINAL`].
pub fn comprimir(dados: &[u8]) -> Result<Vec<u8>, ErroFfi> {
    if dados.len() > MAX_ORIGINAL {
        return Err(ErroFfi::TamanhoDemasiado {
            max: MAX_ORIGINAL,
            recebido: dados.len(),
        });
    }
    let limite = rle_limite(dados.len()).ok_or(ErroFfi::FalhaNativa)?;
    let mut saida = vec![0u8; limite];
    // SAFETY: `dados` e `saida` são válidos pelos respectivos tamanhos; a
    // saída tem `limite` bytes, que cobre o pior caso; C não guarda ponteiros.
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

/// Descomprime RLE conferindo o tamanho original esperado.
///
/// # Errors
///
/// Retorna [`ErroFfi::TamanhoDemasiado`] quando `tamanho_original` passa de
/// [`MAX_ORIGINAL`] ou [`ErroFfi::DadosInvalidos`] quando o fluxo é inválido
/// ou não produz exatamente o tamanho esperado.
pub fn descomprimir(comprimido: &[u8], tamanho_original: usize) -> Result<Vec<u8>, ErroFfi> {
    if tamanho_original > MAX_ORIGINAL {
        return Err(ErroFfi::TamanhoDemasiado {
            max: MAX_ORIGINAL,
            recebido: tamanho_original,
        });
    }
    if comprimido.len() > MAX_COMPRIMIDO {
        return Err(ErroFfi::DadosInvalidos);
    }
    let mut saida = vec![0u8; tamanho_original];
    // SAFETY: os dois buffers são válidos pelos tamanhos informados; a saída
    // tem exatamente `tamanho_original` bytes; C não guarda ponteiros.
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
        assert_eq!(crc32c(b""), 0);
        assert_eq!(crc32c(b"armazem"), 0xB64A_92CA);
    }

    #[test]
    fn compressao_ida_e_volta() {
        let casos: [&[u8]; 5] = [
            b"",
            b"a",
            b"aaaaabbbccccccccccccddd",
            b"sem repeticao nenhuma 0123456789",
            &[0u8; 300],
        ];
        for caso in casos {
            let comprimido = comprimir(caso).expect("comprimir");
            let volta = descomprimir(&comprimido, caso.len()).expect("descomprimir");
            assert_eq!(volta.as_slice(), caso);
        }
    }

    #[test]
    fn bloco_longo_tem_corrida() {
        let dados = vec![b'x'; 300];
        let comprimido = comprimir(&dados).expect("comprimir");
        assert!(comprimido.len() < dados.len());
        assert_eq!(descomprimir(&comprimido, dados.len()).expect("volta"), dados);
    }

    #[test]
    fn rejeita_fluxo_corrompido_e_tamanho_errado() {
        assert_eq!(
            descomprimir(&[0x82, b'a'], 2),
            Err(ErroFfi::DadosInvalidos)
        );
        assert_eq!(
            descomprimir(&[0x82], 3),
            Err(ErroFfi::DadosInvalidos)
        );
        let comprimido = comprimir(b"abc").expect("comprimir");
        assert_eq!(
            descomprimir(&comprimido, 2),
            Err(ErroFfi::DadosInvalidos)
        );
    }

    #[test]
    fn respeita_limites() {
        assert!(comprimir(&vec![0u8; MAX_ORIGINAL + 1]).is_err());
        assert!(descomprimir(&[], MAX_ORIGINAL + 1).is_err());
    }
}
