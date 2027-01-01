//! Contrato de `unsafe`: toda operação insegura fica atrás de uma função que
//! valida as precondições. O chamador de fora nunca precisa de `unsafe`.
#![deny(unsafe_op_in_unsafe_fn)]

/// Lê um `u32` little-endian de qualquer posição de `bytes`, mesmo sem
/// alinhamento. Devolve `None` quando não há quatro bytes disponíveis.
///
/// Esta é a fronteira segura: o `unsafe` interno só roda depois da checagem
/// de tamanho e o contrato fica documentado na função auxiliar.
#[must_use]
pub fn ler_u32_nao_alinhado(bytes: &[u8], offset: usize) -> Option<u32> {
    let fim = offset.checked_add(4)?;
    let fatia = bytes.get(offset..fim)?;
    // SAFETY: `fatia` tem exatamente 4 bytes e continua viva durante a leitura;
    // `read_unaligned` aceita qualquer alinhamento e não cria referência.
    Some(unsafe { ler_quatro_bytes(fatia.as_ptr()) })
}

/// # Safety
///
/// `ptr` precisa ser válido para leitura de exatamente 4 bytes durante a
/// chamada. O endereço não precisa estar alinhado a 4.
unsafe fn ler_quatro_bytes(ptr: *const u8) -> u32 {
    // SAFETY: garantido pelo contrato da função; o cast é para um tipo de
    // 4 bytes e `read_unaligned` não exige alinhamento.
    let nativo = unsafe { ptr.cast::<u32>().read_unaligned() };
    u32::from_le(nativo)
}

/// Versão sem `unsafe`, usada para conferir o resultado da leitura crua.
#[must_use]
pub fn ler_u32_seguro(bytes: &[u8], offset: usize) -> Option<u32> {
    let fim = offset.checked_add(4)?;
    let fatia = bytes.get(offset..fim)?;
    let array: [u8; 4] = fatia.try_into().ok()?;
    Some(u32::from_le_bytes(array))
}

/// Converte bytes em `&str` validando UTF-8 antes de chamar a versão unchecked.
///
/// `std::str::from_utf8` já devolve `&str`; a versão unchecked aparece aqui só
/// para mostrar o padrão "valide uma vez, use `unsafe` depois" em código que
/// precisa reaproveitar uma validação cara.
///
/// # Errors
///
/// Retorna o erro de UTF-8 quando os bytes não formam texto válido.
pub fn texto_utf8(bytes: &[u8]) -> Result<&str, std::str::Utf8Error> {
    std::str::from_utf8(bytes)?;
    // SAFETY: a linha anterior provou que `bytes` é UTF-8 válido e o empréstimo
    // garante que o conteúdo não muda enquanto `&str` existir.
    Ok(unsafe { std::str::from_utf8_unchecked(bytes) })
}

fn main() {
    // 0x11223344 em little-endian ocupa [0x44, 0x33, 0x22, 0x11].
    let dados = [0xAA, 0x44, 0x33, 0x22, 0x11, 0xBB];

    for offset in [0usize, 1, 2] {
        let cru = ler_u32_nao_alinhado(&dados, offset);
        let seguro = ler_u32_seguro(&dados, offset);
        println!("offset {offset}: cru={cru:?} seguro={seguro:?}");
        assert_eq!(cru, seguro);
    }

    let fora = ler_u32_nao_alinhado(&dados, 3);
    println!("offset 3 (só 3 bytes restantes): {fora:?}");
    assert_eq!(fora, None);

    println!("utf8 válido: {:?}", texto_utf8(b"armazem"));
    println!("utf8 inválido: {:?}", texto_utf8(&[0xFF, 0xFE]).is_err());
}
