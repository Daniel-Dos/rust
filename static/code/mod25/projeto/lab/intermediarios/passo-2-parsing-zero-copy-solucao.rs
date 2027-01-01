//! Passo 2 do laboratório do Módulo 07: parsing zero-copy do WAL.
//!
//! Reaproveita o codec e o leitor do passo 1 como oráculo. Os registros lidos
//! agora emprestam chave e valor do buffer original em vez de copiar cada
//! campo para um `Vec` novo. Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-2-parsing-zero-copy-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-1-baseline-solucao.rs"]
pub mod base;

use base::{
    ErroWal, Lsn, MAX_PAYLOAD, Registro, TAM_CABECALHO, TIPO_DELETE, TIPO_PUT, crc32c_partes,
};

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
    pub fn lsn(&self) -> Lsn {
        match self {
            Self::Put { lsn, .. } | Self::Delete { lsn, .. } => *lsn,
        }
    }
}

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

/// Lê o segmento devolvendo fatias para o buffer original.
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
        if crc32c_partes(&[&cabecalho[..16], payload]) != esperado {
            return Err(corrupcao(inicio, "checksum não bate"));
        }
        if lsn <= ultimo_lsn {
            return Err(ErroWal::LsnForaDeOrdem {
                lsn,
                anterior: ultimo_lsn,
            });
        }
        let registro = decodificar_ref(Lsn(lsn), tipo, payload, inicio)?;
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

/// Busca linear portátil; no workspace o mesmo papel é feito por `memchr`,
/// que compara bytes em blocos largos.
pub fn encontrar_byte(bytes: &[u8], alvo: u8) -> Option<usize> {
    bytes.iter().position(|&byte| byte == alvo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use base::{codificar, ler_tudo};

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
    fn parsing_zero_copy_bate_com_o_baseline() {
        let registros = vec![
            put(1, b"sku-1", b"abc"),
            delete(2, b"sku-1"),
            put(3, b"sku-2", b""),
        ];
        let mut bytes = Vec::new();
        for registro in &registros {
            bytes.extend(codificar(registro));
        }
        let baseline = ler_tudo(&bytes).expect("baseline valido");
        let rapido = ler_segmento_ref(&bytes).expect("rapido valido");
        let convertidos: Vec<Registro> = rapido.registros.iter().copied().map(para_registro).collect();
        assert_eq!(convertidos, baseline);
        assert_eq!(rapido.bytes_validos, bytes.len());
        assert!(!rapido.cauda_truncada);
    }

    #[test]
    fn fatias_apontam_para_o_buffer_original() {
        let bytes = codificar(&put(7, b"chave", b"valor"));
        let lido = ler_segmento_ref(&bytes).expect("valido");
        let base = bytes.as_ptr() as usize;
        let fim = base + bytes.len();
        let RegistroRef::Put { chave, valor, .. } = lido.registros[0] else {
            panic!("esperado Put");
        };
        assert!((base..fim).contains(&(chave.as_ptr() as usize)));
        assert!((base..fim).contains(&(valor.as_ptr() as usize)));
        assert_eq!(chave, b"chave");
        assert_eq!(valor, b"valor");
    }

    #[test]
    fn corte_na_cauda_e_corrupcao_tem_o_mesmo_comportamento() {
        let mut bytes = codificar(&put(1, b"sku-1", b"abc"));
        let segundo = codificar(&put(2, b"sku-2", b"def"));
        let inicio_segundo = bytes.len();
        bytes.extend(&segundo);
        for corte in inicio_segundo + 1..bytes.len() {
            let lido = ler_segmento_ref(&bytes[..corte]).expect("corte valido");
            assert!(lido.cauda_truncada);
            assert_eq!(lido.registros.len(), 1);
        }
        let mut corrompido = bytes;
        corrompido[24] ^= 1;
        assert!(matches!(
            ler_segmento_ref(&corrompido),
            Err(ErroWal::Corrupcao { .. })
        ));
    }

    #[test]
    fn busca_de_byte_usa_o_mesmo_contrato() {
        assert_eq!(encontrar_byte(b"chave=valor", b'='), Some(5));
        assert_eq!(encontrar_byte(b"chave", b'='), None);
    }
}
