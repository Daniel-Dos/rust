//! Caminho rápido do `armazem`: CRC32C com SSE4.2, parsing zero-copy do WAL,
//! índice compacto SoA e utilitários de varredura com `memchr`.
//!
//! O crate `armazem-wal` continua sendo a implementação de referência. Este
//! crate replica o mesmo formato e é comparado com ele nos testes e no
//! binário `armazem-bench`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::cmp::Ordering;

use armazem_wal::{ErroWal, Lsn, MAX_PAYLOAD, Registro, TAM_CABECALHO, TIPO_DELETE, TIPO_PUT};

// --- CRC32C -----------------------------------------------------------------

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

fn crc32c_partes_escalar(partes: &[&[u8]]) -> u32 {
    let mut crc = !0u32;
    for parte in partes {
        for &byte in *parte {
            let indice = ((crc as u8) ^ byte) as usize;
            crc = TABELA[indice] ^ (crc >> 8);
        }
    }
    !crc
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn crc32c_partes_sse42(partes: &[&[u8]]) -> u32 {
    use std::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};

    let mut crc = !0u64;
    for parte in partes {
        let mut posicao = 0usize;
        while posicao + 8 <= parte.len() {
            let bloco: [u8; 8] = parte[posicao..posicao + 8].try_into().expect("8 bytes");
            crc = _mm_crc32_u64(crc, u64::from_le_bytes(bloco));
            posicao += 8;
        }
        for &byte in &parte[posicao..] {
            crc = _mm_crc32_u8(crc as u32, byte) as u64;
        }
    }
    !(crc as u32)
}

/// CRC32C das partes concatenadas, escolhendo SSE4.2 em runtime quando existe.
#[must_use]
pub fn crc32c_partes(partes: &[&[u8]]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("sse4.2") {
            // SAFETY: a checagem dinâmica confirma que a CPU executa SSE4.2.
            return unsafe { crc32c_partes_sse42(partes) };
        }
    }
    crc32c_partes_escalar(partes)
}

/// CRC32C de uma fatia contínua.
#[must_use]
pub fn crc32c(dados: &[u8]) -> u32 {
    crc32c_partes(&[dados])
}

/// Fallback escalar, exposto para testes de equivalência.
#[must_use]
pub fn crc32c_escalar(dados: &[u8]) -> u32 {
    crc32c_partes_escalar(&[dados])
}

// --- Parsing zero-copy ------------------------------------------------------

/// Registro que empresta chave e valor do buffer original do segmento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistroRef<'a> {
    Put {
        lsn: Lsn,
        chave: &'a [u8],
        valor: &'a [u8],
    },
    Delete {
        lsn: Lsn,
        chave: &'a [u8],
    },
}

impl RegistroRef<'_> {
    #[must_use]
    pub const fn lsn(&self) -> Lsn {
        match self {
            Self::Put { lsn, .. } | Self::Delete { lsn, .. } => *lsn,
        }
    }
}

/// Resultado da leitura zero-copy de um segmento.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentoRef<'a> {
    pub registros: Vec<RegistroRef<'a>>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

fn corrupcao(offset: usize, motivo: &'static str) -> ErroWal {
    ErroWal::Corrupcao { offset, motivo }
}

fn decodificar_ref<'a>(
    lsn: Lsn,
    tipo: u8,
    payload: &'a [u8],
    offset: usize,
) -> Result<RegistroRef<'a>, ErroWal> {
    let tamanho_chave = payload
        .get(0..2)
        .map(|b| u16::from_be_bytes(b.try_into().expect("2 bytes")) as usize)
        .ok_or_else(|| corrupcao(offset, "chave ausente"))?;
    let fim_chave = 2usize
        .checked_add(tamanho_chave)
        .ok_or_else(|| corrupcao(offset, "tamanho estourou"))?;
    let chave = payload
        .get(2..fim_chave)
        .ok_or_else(|| corrupcao(offset, "chave curta"))?;

    match tipo {
        TIPO_DELETE => {
            if fim_chave != payload.len() {
                return Err(corrupcao(offset, "bytes sobrando no DELETE"));
            }
            Ok(RegistroRef::Delete { lsn, chave })
        }
        TIPO_PUT => {
            let inicio_valor = fim_chave;
            let fim_tamanho = inicio_valor
                .checked_add(4)
                .ok_or_else(|| corrupcao(offset, "tamanho estourou"))?;
            let tamanho_valor = payload
                .get(inicio_valor..fim_tamanho)
                .map(|b| u32::from_be_bytes(b.try_into().expect("4 bytes")) as usize)
                .ok_or_else(|| corrupcao(offset, "valor ausente"))?;
            let fim_valor = fim_tamanho
                .checked_add(tamanho_valor)
                .ok_or_else(|| corrupcao(offset, "tamanho estourou"))?;
            let valor = payload
                .get(fim_tamanho..fim_valor)
                .ok_or_else(|| corrupcao(offset, "valor curto"))?;
            if fim_valor != payload.len() {
                return Err(corrupcao(offset, "bytes sobrando no PUT"));
            }
            Ok(RegistroRef::Put { lsn, chave, valor })
        }
        _ => Err(corrupcao(offset, "tipo de registro desconhecido")),
    }
}

/// Lê todos os registros sem copiar chaves nem valores para novos `Vec<u8>`.
///
/// A tolerância a truncamento na cauda e as mensagens de erro são as mesmas de
/// [`armazem_wal::ler_segmento`].
///
/// # Errors
///
/// Retorna [`ErroWal::Corrupcao`] ou [`ErroWal::LsnForaDeOrdem`] quando o log
/// não é consistente.
pub fn ler_segmento_ref(bytes: &[u8]) -> Result<SegmentoRef<'_>, ErroWal> {
    let mut pos = 0usize;
    let mut ultimo_lsn = 0u64;
    let mut registros = Vec::new();

    while pos < bytes.len() {
        let inicio = pos;
        let fim_cabecalho = inicio
            .checked_add(TAM_CABECALHO)
            .ok_or_else(|| corrupcao(inicio, "tamanho estourou o usize"))?;
        if bytes.len() < fim_cabecalho {
            return Ok(SegmentoRef {
                registros,
                bytes_validos: inicio,
                cauda_truncada: true,
            });
        }
        let cabecalho = &bytes[inicio..fim_cabecalho];
        let lsn = u64::from_be_bytes(cabecalho[0..8].try_into().expect("8 bytes"));
        let tipo = cabecalho[8];
        let flags = cabecalho[9];
        let reservado = u16::from_be_bytes(cabecalho[10..12].try_into().expect("2 bytes"));
        let tamanho = u32::from_be_bytes(cabecalho[12..16].try_into().expect("4 bytes")) as usize;
        let esperado = u32::from_be_bytes(cabecalho[16..20].try_into().expect("4 bytes"));

        if flags != 0 || reservado != 0 {
            return Err(corrupcao(inicio, "flags ou reservado diferentes de zero"));
        }
        if tamanho > MAX_PAYLOAD {
            return Err(corrupcao(inicio, "tamanho acima do limite"));
        }
        let fim = inicio
            .checked_add(TAM_CABECALHO)
            .and_then(|valor| valor.checked_add(tamanho))
            .ok_or_else(|| corrupcao(inicio, "tamanho estourou o usize"))?;
        if fim > bytes.len() {
            return Ok(SegmentoRef {
                registros,
                bytes_validos: inicio,
                cauda_truncada: true,
            });
        }

        let payload = &bytes[fim_cabecalho..fim];
        let calculado = crc32c_partes(&[&cabecalho[..16], payload]);
        if calculado != esperado {
            return Err(corrupcao(inicio, "checksum não bate"));
        }
        if lsn <= ultimo_lsn {
            return Err(ErroWal::LsnForaDeOrdem {
                lsn,
                anterior: ultimo_lsn,
            });
        }
        let registro = decodificar_ref(Lsn::novo(lsn), tipo, payload, inicio)?;
        registros.push(registro);
        ultimo_lsn = lsn;
        pos = fim;
    }

    Ok(SegmentoRef {
        registros,
        bytes_validos: pos,
        cauda_truncada: false,
    })
}

// --- Índice compacto SoA ----------------------------------------------------

/// Índice imutável ordenado por chave, com os bytes em duas arenas e os
/// metadados em vetores paralelos (SoA).
#[derive(Debug, Clone, Default)]
pub struct IndiceCompacto {
    chaves: Vec<u8>,
    valores: Vec<u8>,
    chave_inicio: Vec<u32>,
    chave_tam: Vec<u32>,
    valor_inicio: Vec<u32>,
    valor_tam: Vec<u32>,
}

impl IndiceCompacto {
    /// Constrói o índice a partir de pares; chaves repetidas mantêm o último
    /// valor informado.
    #[must_use]
    pub fn novo(mut pares: Vec<(Vec<u8>, Vec<u8>)>) -> Self {
        pares.sort_by(|a, b| a.0.cmp(&b.0));
        let mut ordenados: Vec<(Vec<u8>, Vec<u8>)> = Vec::with_capacity(pares.len());
        for (chave, valor) in pares {
            match ordenados.last_mut() {
                Some((ultima, ultimo_valor)) if *ultima == chave => *ultimo_valor = valor,
                _ => ordenados.push((chave, valor)),
            }
        }

        let mut indice = Self::default();
        let total_chaves: usize = ordenados.iter().map(|(chave, _)| chave.len()).sum();
        let total_valores: usize = ordenados.iter().map(|(_, valor)| valor.len()).sum();
        indice.chaves.reserve(total_chaves);
        indice.valores.reserve(total_valores);
        indice.chave_inicio.reserve(ordenados.len());
        indice.chave_tam.reserve(ordenados.len());
        indice.valor_inicio.reserve(ordenados.len());
        indice.valor_tam.reserve(ordenados.len());

        for (chave, valor) in ordenados {
            let inicio_chave = u32::try_from(indice.chaves.len()).expect("indice maior que 4 GiB");
            let tamanho_chave = u32::try_from(chave.len()).expect("chave maior que 4 GiB");
            indice.chaves.extend_from_slice(&chave);
            let inicio_valor = u32::try_from(indice.valores.len()).expect("indice maior que 4 GiB");
            let tamanho_valor = u32::try_from(valor.len()).expect("valor maior que 4 GiB");
            indice.valores.extend_from_slice(&valor);

            indice.chave_inicio.push(inicio_chave);
            indice.chave_tam.push(tamanho_chave);
            indice.valor_inicio.push(inicio_valor);
            indice.valor_tam.push(tamanho_valor);
        }
        indice
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.chave_inicio.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.chave_inicio.is_empty()
    }

    #[must_use]
    pub fn chave(&self, indice: usize) -> &[u8] {
        let inicio = self.chave_inicio[indice] as usize;
        let fim = inicio + self.chave_tam[indice] as usize;
        &self.chaves[inicio..fim]
    }

    #[must_use]
    pub fn valor(&self, indice: usize) -> &[u8] {
        let inicio = self.valor_inicio[indice] as usize;
        let fim = inicio + self.valor_tam[indice] as usize;
        &self.valores[inicio..fim]
    }

    /// Busca binária na arena ordenada. As fatias devolvidas vivem enquanto o
    /// índice viver; nenhuma cópia é feita na consulta.
    #[must_use]
    pub fn obter(&self, procurada: &[u8]) -> Option<&[u8]> {
        let mut esquerda = 0usize;
        let mut direita = self.len();
        while esquerda < direita {
            let meio = esquerda + (direita - esquerda) / 2;
            match self.chave(meio).cmp(procurada) {
                Ordering::Less => esquerda = meio + 1,
                Ordering::Greater => direita = meio,
                Ordering::Equal => return Some(self.valor(meio)),
            }
        }
        None
    }

    /// Estimativa dos bytes de dados e metadados do índice.
    #[must_use]
    pub fn memoria_aproximada(&self) -> usize {
        self.chaves.len()
            + self.valores.len()
            + (self.chave_inicio.len()
                + self.chave_tam.len()
                + self.valor_inicio.len()
                + self.valor_tam.len())
                * std::mem::size_of::<u32>()
    }

    /// Converte para os registros de referência do `armazem-wal`, útil para
    /// comparar resultados em testes.
    #[must_use]
    pub fn para_registros_comparaveis(&self) -> Vec<(Vec<u8>, Vec<u8>)> {
        (0..self.len())
            .map(|i| (self.chave(i).to_vec(), self.valor(i).to_vec()))
            .collect()
    }
}

// --- Varredura com memchr ---------------------------------------------------

/// Encontra a primeira ocorrência de um byte com `memchr`.
#[must_use]
pub fn encontrar_byte(bytes: &[u8], alvo: u8) -> Option<usize> {
    memchr::memchr(alvo, bytes)
}

/// Divide texto em linhas sem copiar: cada item é uma fatia de `texto`.
#[must_use]
pub fn dividir_linhas(texto: &str) -> Vec<&str> {
    let bytes = texto.as_bytes();
    let mut linhas = Vec::new();
    let mut inicio = 0usize;
    for pos in memchr::memchr_iter(b'\n', bytes) {
        linhas.push(&texto[inicio..pos]);
        inicio = pos + 1;
    }
    if inicio < bytes.len() {
        linhas.push(&texto[inicio..]);
    }
    linhas
}

/// Converte um `Registro` de referência no registro dono do `armazem-wal`.
#[must_use]
pub fn para_registro(registro: RegistroRef<'_>) -> Registro {
    match registro {
        RegistroRef::Put { lsn, chave, valor } => Registro::Put {
            lsn,
            chave: chave.to_vec(),
            valor: valor.to_vec(),
        },
        RegistroRef::Delete { lsn, chave } => Registro::Delete {
            lsn,
            chave: chave.to_vec(),
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use armazem_wal::{codificar, ler_tudo};

    fn put(lsn: u64, chave: &[u8], valor: &[u8]) -> Registro {
        Registro::Put {
            lsn: Lsn::novo(lsn),
            chave: chave.to_vec(),
            valor: valor.to_vec(),
        }
    }

    fn delete(lsn: u64, chave: &[u8]) -> Registro {
        Registro::Delete {
            lsn: Lsn::novo(lsn),
            chave: chave.to_vec(),
        }
    }

    #[test]
    fn crc_bate_com_o_wal_e_com_o_vetor_conhecido() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
        assert_eq!(crc32c_escalar(b"123456789"), 0xE306_9283);
        assert_eq!(crc32c_partes(&[b"1234", b"56789"]), 0xE306_9283);

        let dados: Vec<u8> = (0..4096).map(|i| (i * 37 + 11) as u8).collect();
        assert_eq!(crc32c(&dados), armazem_wal::crc32c(&dados));
        assert_eq!(crc32c_escalar(&dados), armazem_wal::crc32c(&dados));
    }

    #[test]
    fn parsing_zero_copy_bate_com_o_leitor_do_wal() {
        let registros = vec![
            put(1, b"sku-1", b"abc"),
            delete(2, b"sku-1"),
            put(3, b"sku-2", b""),
        ];
        let mut bytes = Vec::new();
        for registro in &registros {
            bytes.extend(codificar(registro));
        }
        let lido = ler_tudo(&bytes).expect("baseline valido");
        let rapido = ler_segmento_ref(&bytes).expect("leitura rapida valida");
        assert!(!rapido.cauda_truncada);
        assert_eq!(rapido.bytes_validos, bytes.len());
        let convertidos: Vec<Registro> = rapido
            .registros
            .iter()
            .copied()
            .map(para_registro)
            .collect();
        assert_eq!(convertidos, lido);

        // Chaves e valores apontam para dentro do buffer original.
        let base = bytes.as_ptr() as usize;
        let fim = base + bytes.len();
        for registro in &rapido.registros {
            let chave = match registro {
                RegistroRef::Put { chave, .. } | RegistroRef::Delete { chave, .. } => *chave,
            };
            let ponteiro = chave.as_ptr() as usize;
            assert!((base..fim).contains(&ponteiro));
        }
    }

    #[test]
    fn parsing_aceita_corte_na_cauda_e_rejeita_corrupcao() {
        let mut bytes = codificar(&put(1, b"sku-1", b"abc"));
        bytes.extend(codificar(&put(2, b"sku-2", b"def")));
        let ultimo = codificar(&put(3, b"sku-3", b"ghi"));
        let inicio_ultimo = bytes.len();
        bytes.extend(&ultimo);

        for corte in inicio_ultimo + 1..bytes.len() {
            let lido = ler_segmento_ref(&bytes[..corte]).expect("corte nao e corrupcao");
            assert!(lido.cauda_truncada, "corte {corte}");
            assert_eq!(lido.registros.len(), 2);
        }

        let mut corrompido = bytes.clone();
        corrompido[25] ^= 1;
        assert!(matches!(
            ler_segmento_ref(&corrompido),
            Err(ErroWal::Corrupcao { .. })
        ));
    }

    #[test]
    fn indice_soa_bate_com_btreemap() {
        use std::collections::BTreeMap;

        let mut pares = Vec::new();
        let mut mapa = BTreeMap::new();
        for i in 0..500u32 {
            let chave = format!("chave-{:05}", (i * 97) % 500);
            let valor = format!("valor-{i:04}").into_bytes();
            pares.push((chave.as_bytes().to_vec(), valor.clone()));
            mapa.insert(chave.into_bytes(), valor);
        }
        // Uma chave repetida deve ficar com o último valor.
        pares.push((b"chave-00000".to_vec(), b"ultimo".to_vec()));
        mapa.insert(b"chave-00000".to_vec(), b"ultimo".to_vec());

        let indice = IndiceCompacto::novo(pares);
        assert_eq!(indice.len(), mapa.len());
        for (chave, valor) in &mapa {
            assert_eq!(indice.obter(chave), Some(valor.as_slice()));
        }
        assert_eq!(indice.obter(b"nao-existe"), None);
        assert_eq!(indice.para_registros_comparaveis().len(), mapa.len());
        assert!(indice.memoria_aproximada() > 0);
    }

    #[test]
    fn memchr_encontra_byte_e_divide_linhas_sem_copiar() {
        assert_eq!(encontrar_byte(b"chave=valor", b'='), Some(5));
        assert_eq!(encontrar_byte(b"chave=valor", b';'), None);
        let texto = "a\nbb\nccc";
        let linhas = dividir_linhas(texto);
        assert_eq!(linhas, vec!["a", "bb", "ccc"]);
        let base = texto.as_ptr() as usize;
        let fim = base + texto.len();
        let ponteiro = linhas[2].as_ptr() as usize;
        assert!((base..fim).contains(&ponteiro));
    }
}
