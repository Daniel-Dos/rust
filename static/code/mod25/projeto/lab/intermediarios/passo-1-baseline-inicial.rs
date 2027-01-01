// TODO: implemente o baseline do WAL e o harness de medição.
//
// Tarefas:
// 1. Defina TAM_CABECALHO=20, MAX_PAYLOAD=1 MiB, TIPO_PUT e TIPO_DELETE.
// 2. Implemente CRC32C com tabela gerada por `const fn` (vetor "123456789"
//    deve dar 0xE306_9283) e `crc32c_partes` sobre partes concatenadas.
// 3. Codifique o registro com lsn u64, tipo, flags, reservado, tamanho,
//    CRC32C e payload (chave_len u16 + chave + valor_len u32 + valor).
// 4. `ler_segmento` aloca cada chave/valor em Vec novo, valida flags,
//    reservado, limite, CRC e LSN crescente, e tolera corte só na cauda.
// 5. `mediana_ms` faz aquecimento, coleta N amostras com Instant e devolve
//    a mediana em milissegundos usando black_box.
// 6. Escreva os testes de CRC conhecido, ida e volta, truncamento e corrupção.

#![allow(dead_code, unused_variables)]

use std::time::{Duration, Instant};

pub const TAM_CABECALHO: usize = 20;
pub const MAX_PAYLOAD: usize = 1024 * 1024;
pub const TIPO_PUT: u8 = 1;
pub const TIPO_DELETE: u8 = 2;

pub fn crc32c_partes(partes: &[&[u8]]) -> u32 {
    todo!("CRC32C byte a byte sobre as partes")
}

pub fn crc32c(dados: &[u8]) -> u32 {
    todo!("delegar para crc32c_partes")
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
        todo!("devolver o LSN do registro")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroWal {
    CaudaTruncada { pendentes: usize },
    Corrupcao { offset: usize, motivo: &'static str },
    LsnForaDeOrdem { lsn: u64, anterior: u64 },
}

pub fn codificar(registro: &Registro) -> Vec<u8> {
    todo!("montar cabeçalho, payload e CRC32C em big-endian")
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentoLido {
    pub registros: Vec<Registro>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

pub fn ler_segmento(bytes: &[u8]) -> Result<SegmentoLido, ErroWal> {
    todo!("ler registros alocando chave e valor, validando CRC, LSN e cauda")
}

pub fn ler_tudo(bytes: &[u8]) -> Result<Vec<Registro>, ErroWal> {
    todo!("rejeitar cauda truncada e devolver os registros")
}

pub fn mediana_ms<F: FnMut() -> usize>(mut funcao: F, amostras: usize) -> f64 {
    todo!("aquecer, medir com Instant/black_box e devolver a mediana")
}
