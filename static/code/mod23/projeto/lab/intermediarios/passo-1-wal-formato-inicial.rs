// TODO: implemente o formato e a leitura do WAL.
//
// Tarefas:
// 1. Defina TAM_CABECALHO=20, MAX_PAYLOAD=1 MiB, TIPO_PUT, TIPO_DELETE,
//    Lsn(u64), Registro e ErroWal.
// 2. Implemente CRC32C com tabela gerada por `const fn`; o vetor
//    "123456789" deve resultar em 0xE306_9283.
// 3. Codifique o cabeçalho em big-endian e calcule o CRC sobre os 16 primeiros
//    bytes mais o payload. O payload leva chave_len u16, chave e, no Put,
//    valor_len u32 e valor.
// 4. Implemente `ler_segmento`: truncamento só é aceito na cauda; valide
//    flags, reservado, limite de payload, CRC e LSN estritamente crescente.
// 5. Escreva os testes de ida e volta, corte em qualquer byte da cauda,
//    corrupção no meio, LSN repetido e tipo desconhecido.

#![allow(dead_code, unused_variables)]

pub const TAM_CABECALHO: usize = 20;
pub const MAX_PAYLOAD: usize = 1024 * 1024;
pub const TIPO_PUT: u8 = 1;
pub const TIPO_DELETE: u8 = 2;

pub fn crc32c_partes(partes: &[&[u8]]) -> u32 {
    todo!("calcular CRC32C Castagnoli sobre as partes em sequência")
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
    todo!("montar payload, cabeçalho e CRC32C em big-endian")
}

fn ler_u16(bytes: &[u8], pos: &mut usize) -> Result<u16, ()> {
    todo!("ler u16 em big-endian avançando pos")
}

fn ler_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, ()> {
    todo!("ler u32 em big-endian avançando pos")
}

fn decodificar_payload(lsn: Lsn, tipo: u8, payload: &[u8]) -> Result<Registro, &'static str> {
    todo!("decodificar Put/Delete e recusar bytes sobrando")
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SegmentoLido {
    pub registros: Vec<Registro>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

/// Tolera truncamento só na cauda. Qualquer byte alterado antes devolve erro.
pub fn ler_segmento(bytes: &[u8]) -> Result<SegmentoLido, ErroWal> {
    todo!("percorrer registros validando cabeçalho, CRC, LSN e cauda")
}

pub fn ler_tudo(bytes: &[u8]) -> Result<Vec<Registro>, ErroWal> {
    todo!("rejeitar cauda truncada e devolver os registros")
}
