//! Write-ahead log do `armazem`: registros tipados, CRC32C e leitura tolerante
//! a truncamento na cauda.
//!
//! O formato de cada registro tem cabeçalho de 20 bytes:
//!
//! ```text
//! lsn: u64 | tipo: u8 | flags: u8 | reservado: u16 | tamanho: u32 | crc32c: u32
//! ```
//!
//! O CRC32C (Castagnoli) cobre os 16 primeiros bytes do cabeçalho e o payload.
//! Números são gravados em big-endian.

use std::fmt;
use std::io;

/// Tamanho do cabeçalho de um registro de WAL.
pub const TAM_CABECALHO: usize = 20;

/// Maior payload aceito em um registro.
pub const MAX_PAYLOAD: usize = 1024 * 1024;

/// Tipo de registro `Put`.
pub const TIPO_PUT: u8 = 1;

/// Tipo de registro `Delete`.
pub const TIPO_DELETE: u8 = 2;

/// Polinômio CRC32C (Castagnoli) refletido.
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

/// CRC32C das partes concatenadas.
#[must_use]
pub fn crc32c_partes(partes: &[&[u8]]) -> u32 {
    let mut crc = !0u32;
    for parte in partes {
        for &byte in *parte {
            let indice = ((crc as u8) ^ byte) as usize;
            crc = TABELA[indice] ^ (crc >> 8);
        }
    }
    !crc
}

/// CRC32C de uma fatia contínua.
#[must_use]
pub fn crc32c(dados: &[u8]) -> u32 {
    crc32c_partes(&[dados])
}

/// Número de sequência do log, estritamente crescente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Lsn(u64);

impl Lsn {
    #[must_use]
    pub const fn novo(valor: u64) -> Self {
        Self(valor)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn proximo(self) -> Self {
        Self(self.0 + 1)
    }
}

impl fmt::Display for Lsn {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// Operação persistida no WAL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registro {
    Put {
        lsn: Lsn,
        chave: Vec<u8>,
        valor: Vec<u8>,
    },
    Delete {
        lsn: Lsn,
        chave: Vec<u8>,
    },
}

impl Registro {
    #[must_use]
    pub const fn lsn(&self) -> Lsn {
        match self {
            Self::Put { lsn, .. } | Self::Delete { lsn, .. } => *lsn,
        }
    }
}

/// Erros de leitura do log.
#[derive(Debug, PartialEq, Eq)]
pub enum ErroWal {
    CaudaTruncada { pendentes: usize },
    Corrupcao { offset: usize, motivo: &'static str },
    LsnForaDeOrdem { lsn: u64, anterior: u64 },
    Io(String),
}

impl fmt::Display for ErroWal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CaudaTruncada { pendentes } => {
                write!(formatter, "cauda truncada com {pendentes} byte(s)")
            }
            Self::Corrupcao { offset, motivo } => {
                write!(formatter, "corrupção no offset {offset}: {motivo}")
            }
            Self::LsnForaDeOrdem { lsn, anterior } => {
                write!(formatter, "LSN {lsn} não é maior que o anterior {anterior}")
            }
            Self::Io(detalhe) => write!(formatter, "erro de I/O no WAL: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroWal {}

impl From<io::Error> for ErroWal {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro.to_string())
    }
}

fn codificar_payload(registro: &Registro) -> Vec<u8> {
    let (chave, valor) = match registro {
        Registro::Put { chave, valor, .. } => (chave.as_slice(), Some(valor.as_slice())),
        Registro::Delete { chave, .. } => (chave.as_slice(), None),
    };
    let mut payload = Vec::new();
    payload.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    payload.extend_from_slice(chave);
    if let Some(valor) = valor {
        payload.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        payload.extend_from_slice(valor);
    }
    payload
}

/// Codifica um registro no formato do WAL.
#[must_use]
pub fn codificar(registro: &Registro) -> Vec<u8> {
    let payload = codificar_payload(registro);
    let tipo = match registro {
        Registro::Put { .. } => TIPO_PUT,
        Registro::Delete { .. } => TIPO_DELETE,
    };
    let mut cabecalho = Vec::with_capacity(TAM_CABECALHO);
    cabecalho.extend_from_slice(&registro.lsn().get().to_be_bytes());
    cabecalho.push(tipo);
    cabecalho.push(0);
    cabecalho.extend_from_slice(&0u16.to_be_bytes());
    cabecalho.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc = crc32c_partes(&[&cabecalho, &payload]);
    cabecalho.extend_from_slice(&crc.to_be_bytes());

    let mut bytes = cabecalho;
    bytes.extend_from_slice(&payload);
    bytes
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Result<u16, ()> {
    let fim = pos.checked_add(2).ok_or(())?;
    let fatia = bytes.get(*pos..fim).ok_or(())?;
    *pos = fim;
    Ok(u16::from_be_bytes(fatia.try_into().map_err(|_| ())?))
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, ()> {
    let fim = pos.checked_add(4).ok_or(())?;
    let fatia = bytes.get(*pos..fim).ok_or(())?;
    *pos = fim;
    Ok(u32::from_be_bytes(fatia.try_into().map_err(|_| ())?))
}

fn decodificar_payload(lsn: Lsn, tipo: u8, payload: &[u8]) -> Result<Registro, &'static str> {
    let mut pos = 0;
    let tamanho_chave = ler_u16(payload, &mut pos).map_err(|()| "chave ausente")? as usize;
    let fim_chave = pos.checked_add(tamanho_chave).ok_or("tamanho estourou")?;
    let chave = payload
        .get(pos..fim_chave)
        .ok_or("chave curta")?
        .to_vec();
    pos = fim_chave;
    match tipo {
        TIPO_DELETE => {
            if pos != payload.len() {
                return Err("bytes sobrando no DELETE");
            }
            Ok(Registro::Delete { lsn, chave })
        }
        TIPO_PUT => {
            let tamanho_valor = ler_u32(payload, &mut pos).map_err(|()| "valor ausente")? as usize;
            let fim_valor = pos.checked_add(tamanho_valor).ok_or("tamanho estourou")?;
            let valor = payload
                .get(pos..fim_valor)
                .ok_or("valor curto")?
                .to_vec();
            if fim_valor != payload.len() {
                return Err("bytes sobrando no PUT");
            }
            Ok(Registro::Put { lsn, chave, valor })
        }
        _ => Err("tipo de registro desconhecido"),
    }
}

/// Resultado da leitura tolerante de um segmento.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentoLido {
    pub registros: Vec<Registro>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

/// Lê todos os registros de um segmento, tolerando truncamento apenas na cauda.
///
/// Um registro incompleto no fim do arquivo interrompe a leitura e marca
/// `cauda_truncada`; um byte alterado em qualquer registro anterior devolve
/// [`ErroWal::Corrupcao`].
///
/// # Errors
///
/// Retorna [`ErroWal::Corrupcao`] ou [`ErroWal::LsnForaDeOrdem`] quando o log
/// não é consistente.
pub fn ler_segmento(bytes: &[u8]) -> Result<SegmentoLido, ErroWal> {
    let mut pos = 0;
    let mut ultimo_lsn = 0u64;
    let mut registros = Vec::new();

    while pos < bytes.len() {
        let inicio = pos;
        if bytes.len() - pos < TAM_CABECALHO {
            return Ok(SegmentoLido {
                registros,
                bytes_validos: inicio,
                cauda_truncada: true,
            });
        }
        let cabecalho = &bytes[pos..pos + TAM_CABECALHO];
        let lsn = u64::from_be_bytes(cabecalho[0..8].try_into().expect("8 bytes"));
        let tipo = cabecalho[8];
        let flags = cabecalho[9];
        let reservado = u16::from_be_bytes(cabecalho[10..12].try_into().expect("2 bytes"));
        let tamanho = u32::from_be_bytes(cabecalho[12..16].try_into().expect("4 bytes")) as usize;
        let esperado = u32::from_be_bytes(cabecalho[16..20].try_into().expect("4 bytes"));

        if flags != 0 || reservado != 0 {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "flags ou reservado diferentes de zero",
            });
        }
        if tamanho > MAX_PAYLOAD {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "tamanho acima do limite",
            });
        }
        let fim = inicio
            .checked_add(TAM_CABECALHO)
            .and_then(|valor| valor.checked_add(tamanho))
            .ok_or(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "tamanho estourou o usize",
            })?;
        if fim > bytes.len() {
            return Ok(SegmentoLido {
                registros,
                bytes_validos: inicio,
                cauda_truncada: true,
            });
        }

        let payload = &bytes[inicio + TAM_CABECALHO..fim];
        let calculado = crc32c_partes(&[&cabecalho[..16], payload]);
        if calculado != esperado {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "checksum não bate",
            });
        }
        if lsn <= ultimo_lsn {
            return Err(ErroWal::LsnForaDeOrdem {
                lsn,
                anterior: ultimo_lsn,
            });
        }
        let registro = decodificar_payload(Lsn::novo(lsn), tipo, payload).map_err(|motivo| {
            ErroWal::Corrupcao {
                offset: inicio,
                motivo,
            }
        })?;
        registros.push(registro);
        ultimo_lsn = lsn;
        pos = fim;
    }

    Ok(SegmentoLido {
        registros,
        bytes_validos: pos,
        cauda_truncada: false,
    })
}

/// Lê um segmento exigindo que ele termine em um registro completo.
///
/// # Errors
///
/// Retorna [`ErroWal::CaudaTruncada`] quando o arquivo termina no meio de um
/// registro, além dos erros de consistência de [`ler_segmento`].
pub fn ler_tudo(bytes: &[u8]) -> Result<Vec<Registro>, ErroWal> {
    let lido = ler_segmento(bytes)?;
    if lido.cauda_truncada {
        return Err(ErroWal::CaudaTruncada {
            pendentes: bytes.len() - lido.bytes_validos,
        });
    }
    Ok(lido.registros)
}

#[cfg(test)]
mod testes {
    use super::*;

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
    fn crc32c_bate_com_vetor_conhecido() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }

    #[test]
    fn ida_e_volta_preserva_registros() {
        let registros = vec![
            put(1, b"sku-1", b"abc"),
            delete(2, b"sku-1"),
            put(3, b"sku-2", b""),
        ];
        let mut bytes = Vec::new();
        for registro in &registros {
            bytes.extend(codificar(registro));
        }
        assert_eq!(ler_tudo(&bytes).expect("log valido"), registros);
    }

    #[test]
    fn truncar_em_qualquer_ponto_da_cauda_marca_truncado() {
        let registro = put(1, b"sku-1", b"abc");
        let bytes = codificar(&registro);
        for corte in 1..bytes.len() {
            let lido = ler_segmento(&bytes[..corte]).expect("truncamento nao e corrupcao");
            assert!(lido.cauda_truncada, "corte {corte}");
            assert!(lido.registros.is_empty());
        }
        assert!(!ler_segmento(&bytes).expect("completo").cauda_truncada);
    }

    #[test]
    fn byte_alterado_no_meio_e_corrupcao() {
        let mut bytes = codificar(&put(1, b"sku-1", b"abc"));
        bytes.extend(codificar(&put(2, b"sku-2", b"def")));
        bytes[0] ^= 1;
        assert!(matches!(ler_tudo(&bytes), Err(ErroWal::Corrupcao { .. })));
    }

    #[test]
    fn lsn_repetido_e_rejeitado() {
        let mut bytes = codificar(&put(1, b"a", b"1"));
        bytes.extend(codificar(&delete(1, b"a")));
        assert!(matches!(
            ler_tudo(&bytes),
            Err(ErroWal::LsnForaDeOrdem { lsn: 1, anterior: 1 })
        ));
    }

    #[test]
    fn tipo_desconhecido_e_corrupcao() {
        let mut bytes = codificar(&put(1, b"a", b"1"));
        bytes[8] = 9;
        let crc = crc32c_partes(&[&bytes[..16], &bytes[TAM_CABECALHO..]]);
        bytes[16..20].copy_from_slice(&crc.to_be_bytes());
        assert!(matches!(
            ler_tudo(&bytes),
            Err(ErroWal::Corrupcao {
                motivo: "tipo de registro desconhecido",
                ..
            })
        ));
    }
}
