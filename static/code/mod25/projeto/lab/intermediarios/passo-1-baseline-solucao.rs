//! Passo 1 do laboratório do Módulo 07: baseline do WAL e harness de medição.
//!
//! Você implementa o formato de registro (cabeçalho de 20 bytes com CRC32C),
//! a leitura que aloca chaves e valores e um medidor de mediana com
//! aquecimento e `black_box`. Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-1-baseline-solucao.rs`.

#![allow(dead_code)]

use std::hint::black_box;
use std::time::{Duration, Instant};

pub const TAM_CABECALHO: usize = 20;
pub const MAX_PAYLOAD: usize = 1024 * 1024;
pub const TIPO_PUT: u8 = 1;
pub const TIPO_DELETE: u8 = 2;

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

/// CRC32C das partes concatenadas, byte a byte (implementação de referência).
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

pub fn crc32c(dados: &[u8]) -> u32 {
    crc32c_partes(&[dados])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Lsn(pub u64);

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
    pub fn lsn(&self) -> Lsn {
        match self {
            Self::Put { lsn, .. } | Self::Delete { lsn, .. } => *lsn,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroWal {
    CaudaTruncada { pendentes: usize },
    Corrupcao { offset: usize, motivo: &'static str },
    LsnForaDeOrdem { lsn: u64, anterior: u64 },
}

fn codificar_payload(registro: &Registro) -> Vec<u8> {
    let (chave, valor) = match registro {
        Registro::Put { chave, valor, .. } => (chave.as_slice(), Some(valor.as_slice())),
        Registro::Delete { chave, .. } => (chave.as_slice(), None),
    };
    let mut payload = Vec::with_capacity(2 + chave.len() + 4 + valor.map_or(0, <[u8]>::len));
    payload.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    payload.extend_from_slice(chave);
    if let Some(valor) = valor {
        payload.extend_from_slice(&(valor.len() as u32).to_be_bytes());
        payload.extend_from_slice(valor);
    }
    payload
}

/// Codifica um registro no formato de cabeçalho de 20 bytes + payload.
pub fn codificar(registro: &Registro) -> Vec<u8> {
    let payload = codificar_payload(registro);
    let tipo = match registro {
        Registro::Put { .. } => TIPO_PUT,
        Registro::Delete { .. } => TIPO_DELETE,
    };
    let mut bytes = Vec::with_capacity(TAM_CABECALHO + payload.len());
    bytes.extend_from_slice(&registro.lsn().0.to_be_bytes());
    bytes.push(tipo);
    bytes.push(0);
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc = crc32c_partes(&[&bytes[..16], &payload]);
    bytes.extend_from_slice(&crc.to_be_bytes());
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
            Ok(Registro::Delete {
                lsn,
                chave,
            })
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
            Ok(Registro::Put {
                lsn,
                chave,
                valor,
            })
        }
        _ => Err("tipo de registro desconhecido"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentoLido {
    pub registros: Vec<Registro>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

/// Baseline: lê o segmento, alocando um `Vec<u8>` novo para cada chave e valor.
pub fn ler_segmento(bytes: &[u8]) -> Result<SegmentoLido, ErroWal> {
    let mut pos = 0;
    let mut ultimo_lsn = 0u64;
    let mut registros = Vec::new();
    while pos < bytes.len() {
        let inicio = pos;
        let Some(fim_cabecalho) = inicio.checked_add(TAM_CABECALHO) else {
            return Err(ErroWal::Corrupcao {
                offset: inicio,
                motivo: "tamanho estourou o usize",
            });
        };
        if bytes.len() < fim_cabecalho {
            return Ok(SegmentoLido {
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
        let payload = &bytes[fim_cabecalho..fim];
        if crc32c_partes(&[&cabecalho[..16], payload]) != esperado {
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
        let registro = decodificar_payload(Lsn(lsn), tipo, payload).map_err(|motivo| {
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

pub fn ler_tudo(bytes: &[u8]) -> Result<Vec<Registro>, ErroWal> {
    let lido = ler_segmento(bytes)?;
    if lido.cauda_truncada {
        return Err(ErroWal::CaudaTruncada {
            pendentes: bytes.len() - lido.bytes_validos,
        });
    }
    Ok(lido.registros)
}

/// Mede a mediana de `amostras` execuções, depois de um aquecimento.
pub fn mediana_ms<F: FnMut() -> usize>(mut funcao: F, amostras: usize) -> f64 {
    black_box(funcao());
    let mut tempos: Vec<Duration> = Vec::with_capacity(amostras);
    for _ in 0..amostras {
        let inicio = Instant::now();
        let resultado = funcao();
        let duracao = inicio.elapsed();
        black_box(resultado);
        tempos.push(duracao);
    }
    tempos.sort();
    tempos[tempos.len() / 2].as_secs_f64() * 1000.0
}

#[cfg(test)]
mod testes {
    use super::*;

    fn put(lsn: u64, chave: &[u8], valor: &[u8]) -> Registro {
        Registro::Put {
            lsn: Lsn(lsn),
            chave: chave.to_vec(),
            valor: valor.to_vec(),
        }
    }

    fn delete(lsn: u64, chave: &[u8]) -> Registro {
        Registro::Delete {
            lsn: Lsn(lsn),
            chave: chave.to_vec(),
        }
    }

    #[test]
    fn crc32c_bate_com_o_vetor_conhecido() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
        assert_eq!(crc32c_partes(&[b"1234", b"56789"]), 0xE306_9283);
    }

    #[test]
    fn ida_e_volta_preserva_os_registros() {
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
    fn corte_na_cauda_marca_truncado_e_corrupcao_falha() {
        let mut bytes = codificar(&put(1, b"sku-1", b"abc"));
        bytes.extend(codificar(&put(2, b"sku-2", b"def")));
        let lido = ler_segmento(&bytes[..bytes.len() - 1]).expect("corte nao e corrupcao");
        assert!(lido.cauda_truncada);
        assert_eq!(lido.registros.len(), 1);

        let mut corrompido = bytes;
        corrompido[24] ^= 1;
        assert!(matches!(
            ler_tudo(&corrompido),
            Err(ErroWal::Corrupcao { .. })
        ));
    }

    #[test]
    fn medidor_devolve_mediana_positiva() {
        let ms = mediana_ms(|| black_box(3usize).wrapping_mul(7), 5);
        assert!(ms >= 0.0);
    }
}
