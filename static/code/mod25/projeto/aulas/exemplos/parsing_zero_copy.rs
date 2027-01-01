//! Parsing zero-copy: registros emprestam fatias do buffer original.
//!
//! Formato didático de cada registro (cabeçalho de 8 bytes):
//! `lsn u32 BE | chave_len u16 BE | valor_len u16 BE | chave | valor`.
//! Rode com `rustc --edition 2024 parsing_zero_copy.rs -o /tmp/parsing_zero_copy`.

#[derive(Debug, PartialEq, Eq)]
struct RegistroRef<'a> {
    lsn: u32,
    chave: &'a [u8],
    valor: &'a [u8],
}

const CABECALHO: usize = 8;

fn ler_registros(bytes: &[u8]) -> Result<Vec<RegistroRef<'_>>, &'static str> {
    let mut registros = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let fim_cabecalho = pos.checked_add(CABECALHO).ok_or("overflow")?;
        let cabecalho = bytes.get(pos..fim_cabecalho).ok_or("cabeçalho curto")?;
        let lsn = u32::from_be_bytes(cabecalho[0..4].try_into().expect("4 bytes"));
        let tam_chave = u16::from_be_bytes(cabecalho[4..6].try_into().expect("2 bytes")) as usize;
        let tam_valor = u16::from_be_bytes(cabecalho[6..8].try_into().expect("2 bytes")) as usize;

        let inicio_chave = fim_cabecalho;
        let fim_chave = inicio_chave.checked_add(tam_chave).ok_or("overflow")?;
        let chave = bytes.get(inicio_chave..fim_chave).ok_or("chave curta")?;
        let inicio_valor = fim_chave;
        let fim_valor = inicio_valor.checked_add(tam_valor).ok_or("overflow")?;
        let valor = bytes.get(inicio_valor..fim_valor).ok_or("valor curto")?;

        registros.push(RegistroRef { lsn, chave, valor });
        pos = fim_valor;
    }
    Ok(registros)
}

fn codificar(lsn: u32, chave: &[u8], valor: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(CABECALHO + chave.len() + valor.len());
    bytes.extend_from_slice(&lsn.to_be_bytes());
    bytes.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    bytes.extend_from_slice(&(valor.len() as u16).to_be_bytes());
    bytes.extend_from_slice(chave);
    bytes.extend_from_slice(valor);
    bytes
}

/// `memchr` faz esta busca em blocos largos (SIMD quando disponível). Aqui a
/// versão portátil deixa o exemplo autocontido.
fn encontrar_byte(bytes: &[u8], alvo: u8) -> Option<usize> {
    bytes.iter().position(|&b| b == alvo)
}

fn main() {
    let mut log = Vec::new();
    log.extend(codificar(1, b"sku-1", b"abc"));
    log.extend(codificar(2, b"sku-2", b""));
    log.extend(codificar(3, b"sku-3", b"valor maior"));

    let registros = ler_registros(&log).expect("log válido");
    println!("registros: {}", registros.len());
    for registro in &registros {
        println!(
            "lsn={} chave={} valor={:?}",
            registro.lsn,
            std::str::from_utf8(registro.chave).unwrap(),
            std::str::from_utf8(registro.valor).unwrap()
        );
    }

    // As fatias apontam para dentro de `log`: nenhum byte de chave/valor foi
    // copiado para um Vec novo.
    let base = log.as_ptr() as usize;
    let fim = base + log.len();
    let chave = registros[0].chave.as_ptr() as usize;
    assert!((base..fim).contains(&chave));
    println!("chave emprestada do buffer: {}", chave >= base && chave < fim);

    let texto = b"chave=valor";
    println!("primeiro '=' em {:?}", encontrar_byte(texto, b'='));
    assert_eq!(encontrar_byte(texto, b'='), Some(5));
    assert!(ler_registros(&log[..log.len() - 1]).is_err());
}
