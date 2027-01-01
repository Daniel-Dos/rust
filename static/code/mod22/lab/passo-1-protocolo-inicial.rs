// TODO: implemente o protocolo binário do `armazem`.
//
// Tarefas:
// 1. Defina MAGIC, TAM_CABECALHO=16, MAX_QUADRO=1 MiB (cabeçalho incluído),
//    os opcodes e os códigos de erro.
// 2. Implemente `Quadro::codificar` com big-endian e limite de payload.
// 3. Implemente `Decodificador::alimentar`: acumule bytes, valide magic e
//    tamanho assim que houver 16 bytes e devolva todos os quadros completos.
// 4. Implemente `Leitor` com u8, u16, u32, bytes_exatos, bloco e fim,
//    usando `checked_add` e recusando bytes faltando ou sobrando.
// 5. Codifique e decodifique HELLO/WELCOME, GET/DELETE, PUT, SCAN, VALOR,
//    PAGINA e ERRO.
// 6. Escreva os testes listados no laboratório.

#![allow(dead_code, unused_variables)]

use std::fmt;

pub const MAGIC: [u8; 4] = *b"ARMZ";
pub const TAM_CABECALHO: usize = 16;
/// O quadro inteiro, cabeçalho incluído, não passa de 1 MiB.
pub const MAX_QUADRO: usize = 1024 * 1024;
pub const MAX_PAYLOAD: usize = MAX_QUADRO - TAM_CABECALHO;
pub const MAX_CHAVE: usize = u16::MAX as usize;

pub mod versao {
    /// Usada só no `HELLO`, antes de existir uma versão negociada.
    pub const HANDSHAKE: u8 = 0;
    pub const V1: u8 = 1;
    pub const MINIMA: u8 = 1;
    pub const MAXIMA: u8 = 1;
}

pub mod opcode {
    pub const HELLO: u8 = 0x01;
    pub const WELCOME: u8 = 0x02;
    pub const GET: u8 = 0x10;
    pub const PUT: u8 = 0x11;
    pub const DELETE: u8 = 0x12;
    pub const SCAN: u8 = 0x13;
    pub const OK: u8 = 0x80;
    pub const VALOR: u8 = 0x81;
    pub const PAGINA: u8 = 0x82;
    pub const ERRO: u8 = 0x83;
}

pub mod codigo_erro {
    pub const HANDSHAKE_OBRIGATORIO: u16 = 1;
    pub const VERSAO_NAO_SUPORTADA: u16 = 2;
    pub const OPCODE_DESCONHECIDO: u16 = 3;
    pub const PAYLOAD_INVALIDO: u16 = 4;
    pub const QUADRO_GRANDE: u16 = 5;
    pub const NAO_ENCONTRADO: u16 = 6;
    pub const LIMITE_INVALIDO: u16 = 7;
    pub const INTERNO: u16 = 8;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroCodec {
    MagicInvalido,
    QuadroGrandeDemais(usize),
    PayloadInvalido(&'static str),
    ChaveGrandeDemais(usize),
}

impl fmt::Display for ErroCodec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroCodec::MagicInvalido => write!(f, "magic invalido"),
            ErroCodec::QuadroGrandeDemais(t) => {
                write!(f, "quadro de {t} bytes passa do limite de {MAX_QUADRO}")
            }
            ErroCodec::PayloadInvalido(motivo) => write!(f, "payload invalido: {motivo}"),
            ErroCodec::ChaveGrandeDemais(t) => write!(f, "chave de {t} bytes passa de {MAX_CHAVE}"),
        }
    }
}

impl std::error::Error for ErroCodec {}

/// Um quadro já decodificado. Os campos do cabeçalho ficam separados do
/// payload, que cada opcode interpreta do seu jeito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quadro {
    pub versao: u8,
    pub opcode: u8,
    pub flags: u16,
    pub id: u32,
    pub payload: Vec<u8>,
}

impl Quadro {
    pub fn novo(versao: u8, opcode: u8, id: u32, payload: Vec<u8>) -> Self {
        Self {
            versao,
            opcode,
            flags: 0,
            id,
            payload,
        }
    }

    pub fn codificar(&self) -> Result<Vec<u8>, ErroCodec> {
        todo!("serializar cabeçalho e payload em big-endian")
    }
}

/// Decodificador incremental: aceita pedaços arbitrários e devolve cada
/// quadro completo assim que todos os bytes dele chegarem.
#[derive(Default)]
pub struct Decodificador {
    buf: Vec<u8>,
}

impl Decodificador {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn alimentar(&mut self, bytes: &[u8]) -> Result<Vec<Quadro>, ErroCodec> {
        todo!("acumular bytes, validar magic/tamanho e devolver quadros completos")
    }

    pub fn pendentes(&self) -> usize {
        todo!("devolver quantos bytes parciais ainda restam no buffer")
    }
}

struct Leitor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Leitor<'a> {
    fn novo(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn u8(&mut self) -> Result<u8, ErroCodec> {
        todo!("ler 1 byte")
    }

    fn u16(&mut self) -> Result<u16, ErroCodec> {
        todo!("ler u16 em big-endian")
    }

    fn u32(&mut self) -> Result<u32, ErroCodec> {
        todo!("ler u32 em big-endian")
    }

    fn bytes_exatos(&mut self, n: usize) -> Result<&'a [u8], ErroCodec> {
        todo!("ler n bytes com checked_add e erro se faltar")
    }

    fn bloco(&mut self) -> Result<Vec<u8>, ErroCodec> {
        todo!("ler u32 de tamanho seguido dos bytes")
    }

    fn fim(&self) -> Result<(), ErroCodec> {
        todo!("erro se sobrar byte no payload")
    }
}

fn texto(tamanho: usize, campo: &str) -> Result<(), ErroCodec> {
    todo!("validar tamanho do texto antes de serializar")
}

fn escrever_bloco(destino: &mut Vec<u8>, bytes: &[u8]) {
    todo!("escrever u32 de tamanho e os bytes")
}

// --- HELLO e WELCOME -------------------------------------------------------

pub fn codificar_hello(minima: u8, maxima: u8) -> Vec<u8> {
    todo!("payload [minima, maxima]")
}

pub fn decodificar_hello(payload: &[u8]) -> Result<(u8, u8), ErroCodec> {
    todo!("ler minima/maxima e exigir minima <= maxima")
}

pub fn codificar_welcome(versao_escolhida: u8, max_quadro: u32) -> Vec<u8> {
    todo!("versao u8 + max_quadro u32 em big-endian")
}

pub fn decodificar_welcome(payload: &[u8]) -> Result<(u8, u32), ErroCodec> {
    todo!("ler versao e max_quadro")
}

// --- GET, DELETE, PUT e SCAN ----------------------------------------------

pub fn codificar_chave(chave: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    todo!("chave_len u16 + chave, respeitando MAX_CHAVE")
}

pub fn decodificar_chave(payload: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    todo!("ler chave u16 e exigir fim do payload")
}

pub fn codificar_put(chave: &[u8], valor: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    todo!("chave + bloco de valor")
}

pub fn decodificar_put(payload: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ErroCodec> {
    todo!("ler chave e valor e exigir fim do payload")
}

pub fn codificar_scan(cursor: u32, limite: u16) -> Vec<u8> {
    todo!("cursor u32 + limite u16 em big-endian")
}

pub fn decodificar_scan(payload: &[u8]) -> Result<(u32, u16), ErroCodec> {
    todo!("ler cursor e limite")
}

// --- Respostas -------------------------------------------------------------

pub fn codificar_valor(valor: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    todo!("bloco de valor")
}

pub fn decodificar_valor(payload: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    todo!("ler bloco de valor")
}

/// `proximo == 0` significa que a listagem terminou.
pub fn codificar_pagina(
    proximo: u32,
    itens: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<u8>, ErroCodec> {
    todo!("proximo u32, quantidade u16 e pares chave/valor")
}

pub fn decodificar_pagina(payload: &[u8]) -> Result<(u32, Vec<(Vec<u8>, Vec<u8>)>), ErroCodec> {
    todo!("ler a página e exigir fim do payload")
}

pub fn codificar_erro(codigo: u16, mensagem: &str) -> Vec<u8> {
    todo!("codigo u16 + mensagem UTF-8")
}

pub fn decodificar_erro(payload: &[u8]) -> Result<(u16, String), ErroCodec> {
    todo!("ler codigo e o resto como UTF-8")
}
