// TODO: implemente o parsing zero-copy do WAL.
//
// Tarefas:
// 1. Defina `RegistroRef<'a>` com chave/valor emprestados e `SegmentoRef<'a>`
//    com registros, bytes_validos e cauda_truncada.
// 2. Implemente `decodificar_ref` lendo u16/u32 em big-endian por `get`, sem
//    indexar fora dos limites e recusando bytes sobrando.
// 3. Em `ler_segmento_ref`, replique as validações do baseline (flags,
//    reservado, limite de payload, CRC, LSN crescente e corte na cauda), mas
//    devolva apenas slices do buffer original.
// 4. `para_registro` converte a referência em registro dono para comparar com
//    o oráculo do passo 1.
// 5. `encontrar_byte` busca linearmente; no workspace o mesmo papel é feito
//    por `memchr`.
// 6. Escreva os testes de equivalência, endereços dentro do buffer, corte na
//    cauda, corrupção e busca de byte.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-baseline-inicial.rs"]
pub mod base;

use base::{ErroWal, Lsn, Registro};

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
        todo!("devolver o LSN da referência")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentoRef<'a> {
    pub registros: Vec<RegistroRef<'a>>,
    pub bytes_validos: usize,
    pub cauda_truncada: bool,
}

fn decodificar_ref<'a>(
    lsn: Lsn,
    tipo: u8,
    payload: &'a [u8],
    offset: usize,
) -> Result<RegistroRef<'a>, ErroWal> {
    todo!("ler chave/valor como fatias do payload e validar o fim exato")
}

pub fn ler_segmento_ref(bytes: &[u8]) -> Result<SegmentoRef<'_>, ErroWal> {
    todo!("percorrer o segmento sem copiar chave/valor para Vec")
}

pub fn para_registro(registro: RegistroRef<'_>) -> Registro {
    todo!("converter RegistroRef em Registro dono")
}

pub fn encontrar_byte(bytes: &[u8], alvo: u8) -> Option<usize> {
    todo!("procurar o primeiro byte igual a alvo")
}
