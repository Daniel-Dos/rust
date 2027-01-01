//! Protocolo binário do `armazem`: quadros, codec e payloads.
//!
//! Crate sem I/O: converte `Quadro` em bytes e bytes em `Quadro`. O servidor e
//! o cliente cuidam de socket, timeout e sessão.

#![allow(dead_code)]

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
    pub const V2: u8 = 2;
    pub const MINIMA: u8 = 1;
    pub const MAXIMA: u8 = 2;
}

pub mod opcode {
    pub const HELLO: u8 = 0x01;
    pub const WELCOME: u8 = 0x02;
    pub const GET: u8 = 0x10;
    pub const PUT: u8 = 0x11;
    pub const DELETE: u8 = 0x12;
    pub const SCAN: u8 = 0x13;
    pub const IMPORT: u8 = 0x14;
    pub const HEALTH: u8 = 0x20;
    pub const READY: u8 = 0x21;
    pub const METRICS: u8 = 0x22;
    pub const CAOS_INICIAR: u8 = 0x23;
    pub const CAOS_PARAR: u8 = 0x24;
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
    pub const SOBRECARGA: u16 = 9;
    pub const INDISPONIVEL: u16 = 10;
    pub const SOMENTE_LEITURA: u16 = 11;
    pub const DRENANDO: u16 = 12;
    pub const NAO_PRONTO: u16 = 13;
}

/// Flag do cabeçalho que indica um `traceparent` W3C prefixado ao payload.
pub const FLAG_TRACE: u16 = 0x0001;

/// Prefixa o `traceparent` ao payload e marca a flag correspondente.
///
/// # Errors
///
/// Devolve erro quando o `traceparent` não cabe em um byte de tamanho ou
/// quando o quadro ultrapassa o limite do protocolo.
pub fn anexar_trace(payload: Vec<u8>, traceparent: &str) -> Result<Vec<u8>, ErroCodec> {
    let bytes = traceparent.as_bytes();
    let tamanho = u8::try_from(bytes.len())
        .map_err(|_| ErroCodec::PayloadInvalido("traceparent longo demais"))?;
    let total = 1usize
        .checked_add(bytes.len())
        .and_then(|n| n.checked_add(payload.len()))
        .ok_or(ErroCodec::PayloadInvalido("tamanho do trace estourou"))?;
    if total > MAX_PAYLOAD {
        return Err(ErroCodec::QuadroGrandeDemais(TAM_CABECALHO + total));
    }
    let mut saida = Vec::with_capacity(total);
    saida.push(tamanho);
    saida.extend_from_slice(bytes);
    saida.extend_from_slice(&payload);
    Ok(saida)
}

/// Separa o `traceparent` opcional do payload de um quadro.
///
/// # Errors
///
/// Devolve erro para tamanho inválido, UTF-8 inválido ou payload truncado.
pub fn separar_trace(payload: &[u8]) -> Result<(Option<&str>, &[u8]), ErroCodec> {
    let Some((&tamanho, resto)) = payload.split_first() else {
        return Ok((None, payload));
    };
    let tamanho = tamanho as usize;
    if resto.len() < tamanho {
        return Err(ErroCodec::PayloadInvalido("traceparent truncado"));
    }
    let (trace, dados) = resto.split_at(tamanho);
    let texto = std::str::from_utf8(trace)
        .map_err(|_| ErroCodec::PayloadInvalido("traceparent nao e UTF-8"))?;
    Ok((Some(texto), dados))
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
        if self.payload.len() > MAX_PAYLOAD {
            return Err(ErroCodec::QuadroGrandeDemais(
                TAM_CABECALHO + self.payload.len(),
            ));
        }
        let mut bytes = Vec::with_capacity(TAM_CABECALHO + self.payload.len());
        bytes.extend_from_slice(&MAGIC);
        bytes.push(self.versao);
        bytes.push(self.opcode);
        bytes.extend_from_slice(&self.flags.to_be_bytes());
        bytes.extend_from_slice(&self.id.to_be_bytes());
        bytes.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&self.payload);
        Ok(bytes)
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
        self.buf.extend_from_slice(bytes);
        let mut saida = Vec::new();
        let mut usado = 0;
        loop {
            let resto = &self.buf[usado..];
            if resto.len() < TAM_CABECALHO {
                break;
            }
            if resto[..4] != MAGIC {
                return Err(ErroCodec::MagicInvalido);
            }
            let tamanho = u32::from_be_bytes(resto[12..16].try_into().unwrap()) as usize;
            if tamanho > MAX_PAYLOAD {
                return Err(ErroCodec::QuadroGrandeDemais(TAM_CABECALHO + tamanho));
            }
            if resto.len() < TAM_CABECALHO + tamanho {
                break;
            }
            saida.push(Quadro {
                versao: resto[4],
                opcode: resto[5],
                flags: u16::from_be_bytes(resto[6..8].try_into().unwrap()),
                id: u32::from_be_bytes(resto[8..12].try_into().unwrap()),
                payload: resto[TAM_CABECALHO..TAM_CABECALHO + tamanho].to_vec(),
            });
            usado += TAM_CABECALHO + tamanho;
        }
        if usado > 0 {
            self.buf.drain(..usado);
        }
        Ok(saida)
    }

    pub fn pendentes(&self) -> usize {
        self.buf.len()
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
        Ok(self.bytes_exatos(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, ErroCodec> {
        Ok(u16::from_be_bytes(
            self.bytes_exatos(2)?.try_into().unwrap(),
        ))
    }

    fn u32(&mut self) -> Result<u32, ErroCodec> {
        Ok(u32::from_be_bytes(
            self.bytes_exatos(4)?.try_into().unwrap(),
        ))
    }

    fn bytes_exatos(&mut self, n: usize) -> Result<&'a [u8], ErroCodec> {
        let fim = self
            .pos
            .checked_add(n)
            .ok_or(ErroCodec::PayloadInvalido("comprimento estourou"))?;
        if fim > self.bytes.len() {
            return Err(ErroCodec::PayloadInvalido("bytes faltando"));
        }
        let fatia = &self.bytes[self.pos..fim];
        self.pos = fim;
        Ok(fatia)
    }

    fn bloco(&mut self) -> Result<Vec<u8>, ErroCodec> {
        let n = self.u32()? as usize;
        Ok(self.bytes_exatos(n)?.to_vec())
    }

    fn fim(&self) -> Result<(), ErroCodec> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(ErroCodec::PayloadInvalido("bytes sobrando"))
        }
    }
}

fn texto(tamanho: usize, campo: &str) -> Result<(), ErroCodec> {
    if tamanho > u32::MAX as usize {
        return Err(ErroCodec::PayloadInvalido(match campo {
            "chave" => "chave longa demais",
            _ => "valor longo demais",
        }));
    }
    Ok(())
}

fn escrever_bloco(destino: &mut Vec<u8>, bytes: &[u8]) {
    destino.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    destino.extend_from_slice(bytes);
}

// --- HELLO e WELCOME -------------------------------------------------------

pub fn codificar_hello(minima: u8, maxima: u8) -> Vec<u8> {
    vec![minima, maxima]
}

pub fn decodificar_hello(payload: &[u8]) -> Result<(u8, u8), ErroCodec> {
    let mut l = Leitor::novo(payload);
    let minima = l.u8()?;
    let maxima = l.u8()?;
    l.fim()?;
    if minima > maxima {
        return Err(ErroCodec::PayloadInvalido("faixa de versao invertida"));
    }
    Ok((minima, maxima))
}

pub fn codificar_welcome(versao_escolhida: u8, max_quadro: u32) -> Vec<u8> {
    let mut p = vec![versao_escolhida];
    p.extend_from_slice(&max_quadro.to_be_bytes());
    p
}

pub fn decodificar_welcome(payload: &[u8]) -> Result<(u8, u32), ErroCodec> {
    let mut l = Leitor::novo(payload);
    let versao = l.u8()?;
    let max_quadro = l.u32()?;
    l.fim()?;
    Ok((versao, max_quadro))
}

// --- GET, DELETE, PUT e SCAN ----------------------------------------------

pub fn codificar_chave(chave: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    if chave.len() > MAX_CHAVE {
        return Err(ErroCodec::ChaveGrandeDemais(chave.len()));
    }
    let mut p = Vec::with_capacity(2 + chave.len());
    p.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    p.extend_from_slice(chave);
    Ok(p)
}

pub fn decodificar_chave(payload: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    let mut l = Leitor::novo(payload);
    let n = l.u16()? as usize;
    let chave = l.bytes_exatos(n)?.to_vec();
    l.fim()?;
    Ok(chave)
}

pub fn codificar_put(chave: &[u8], valor: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    if chave.len() > MAX_CHAVE {
        return Err(ErroCodec::ChaveGrandeDemais(chave.len()));
    }
    texto(valor.len(), "valor")?;
    let mut p = Vec::with_capacity(2 + chave.len() + 4 + valor.len());
    p.extend_from_slice(&(chave.len() as u16).to_be_bytes());
    p.extend_from_slice(chave);
    escrever_bloco(&mut p, valor);
    Ok(p)
}

pub fn decodificar_put(payload: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ErroCodec> {
    let mut l = Leitor::novo(payload);
    let n = l.u16()? as usize;
    let chave = l.bytes_exatos(n)?.to_vec();
    let valor = l.bloco()?;
    l.fim()?;
    Ok((chave, valor))
}

pub fn codificar_scan(cursor: u32, limite: u16) -> Vec<u8> {
    let mut p = Vec::with_capacity(6);
    p.extend_from_slice(&cursor.to_be_bytes());
    p.extend_from_slice(&limite.to_be_bytes());
    p
}

pub fn decodificar_scan(payload: &[u8]) -> Result<(u32, u16), ErroCodec> {
    let mut l = Leitor::novo(payload);
    let cursor = l.u32()?;
    let limite = l.u16()?;
    l.fim()?;
    Ok((cursor, limite))
}

// --- Respostas -------------------------------------------------------------

pub fn codificar_valor(valor: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    texto(valor.len(), "valor")?;
    let mut p = Vec::with_capacity(4 + valor.len());
    escrever_bloco(&mut p, valor);
    Ok(p)
}

pub fn decodificar_valor(payload: &[u8]) -> Result<Vec<u8>, ErroCodec> {
    let mut l = Leitor::novo(payload);
    let valor = l.bloco()?;
    l.fim()?;
    Ok(valor)
}

/// `proximo == 0` significa que a listagem terminou.
pub fn codificar_pagina(proximo: u32, itens: &[(Vec<u8>, Vec<u8>)]) -> Result<Vec<u8>, ErroCodec> {
    if itens.len() > u16::MAX as usize {
        return Err(ErroCodec::PayloadInvalido("itens demais"));
    }
    let mut p = Vec::new();
    p.extend_from_slice(&proximo.to_be_bytes());
    p.extend_from_slice(&(itens.len() as u16).to_be_bytes());
    for (chave, valor) in itens {
        if chave.len() > MAX_CHAVE {
            return Err(ErroCodec::ChaveGrandeDemais(chave.len()));
        }
        texto(valor.len(), "valor")?;
        p.extend_from_slice(&(chave.len() as u16).to_be_bytes());
        p.extend_from_slice(chave);
        escrever_bloco(&mut p, valor);
    }
    Ok(p)
}

pub type ItemScan = (Vec<u8>, Vec<u8>);
pub type PaginaDecodificada = (u32, Vec<ItemScan>);

pub fn decodificar_pagina(payload: &[u8]) -> Result<PaginaDecodificada, ErroCodec> {
    let mut l = Leitor::novo(payload);
    let proximo = l.u32()?;
    let quantidade = l.u16()? as usize;
    let mut itens = Vec::with_capacity(quantidade.min(64));
    for _ in 0..quantidade {
        let n = l.u16()? as usize;
        let chave = l.bytes_exatos(n)?.to_vec();
        let valor = l.bloco()?;
        itens.push((chave, valor));
    }
    l.fim()?;
    Ok((proximo, itens))
}

pub fn codificar_erro(codigo: u16, mensagem: &str) -> Vec<u8> {
    let mut p = Vec::with_capacity(2 + mensagem.len());
    p.extend_from_slice(&codigo.to_be_bytes());
    p.extend_from_slice(mensagem.as_bytes());
    p
}

pub fn decodificar_erro(payload: &[u8]) -> Result<(u16, String), ErroCodec> {
    let mut l = Leitor::novo(payload);
    let codigo = l.u16()?;
    let resto = &payload[l.pos..];
    let mensagem = std::str::from_utf8(resto)
        .map_err(|_| ErroCodec::PayloadInvalido("mensagem de erro nao e UTF-8"))?
        .to_owned();
    Ok((codigo, mensagem))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta_de_quadro_grande() {
        let original = Quadro::novo(versao::V1, opcode::PUT, 42, vec![0xAB; 2048]);
        let bytes = original.codificar().unwrap();
        let mut dec = Decodificador::novo();
        let quadros = dec.alimentar(&bytes).unwrap();
        assert_eq!(quadros, vec![original]);
        assert_eq!(dec.pendentes(), 0);
    }

    #[test]
    fn um_byte_por_vez_produz_os_mesmos_quadros() {
        let a = Quadro::novo(
            versao::V1,
            opcode::PUT,
            1,
            codificar_put(b"k", b"v").unwrap(),
        );
        let b = Quadro::novo(versao::V1, opcode::GET, 2, codificar_chave(b"k").unwrap());
        let mut stream = a.codificar().unwrap();
        stream.extend(b.codificar().unwrap());
        let mut dec = Decodificador::novo();
        let mut saida = Vec::new();
        for byte in &stream {
            saida.extend(dec.alimentar(std::slice::from_ref(byte)).unwrap());
        }
        assert_eq!(saida, vec![a, b]);
    }

    #[test]
    fn magic_invalido_falha_antes_do_payload() {
        let mut bytes = Quadro::novo(versao::V1, opcode::GET, 1, vec![])
            .codificar()
            .unwrap();
        bytes[0] = b'X';
        let erro = Decodificador::novo().alimentar(&bytes).unwrap_err();
        assert_eq!(erro, ErroCodec::MagicInvalido);
    }

    #[test]
    fn tamanho_acima_do_limite_falha_sem_esperar_o_payload() {
        let mut cabecalho = Quadro::novo(versao::V1, opcode::GET, 1, vec![])
            .codificar()
            .unwrap();
        cabecalho[12..16].copy_from_slice(&((MAX_PAYLOAD + 1) as u32).to_be_bytes());
        let erro = Decodificador::novo().alimentar(&cabecalho).unwrap_err();
        assert_eq!(erro, ErroCodec::QuadroGrandeDemais(MAX_QUADRO + 1));
    }

    #[test]
    fn payload_com_bytes_sobrando_e_rejeitado() {
        let mut p = codificar_chave(b"abc").unwrap();
        p.push(0);
        let erro = decodificar_chave(&p).unwrap_err();
        assert_eq!(erro, ErroCodec::PayloadInvalido("bytes sobrando"));
    }

    #[test]
    fn chave_e_valor_aceitam_bytes_arbitrarios() {
        let chave = vec![0x00, 0xFF, 0x80];
        let valor = vec![0xFE, 0x00, 0x01];
        let p = codificar_put(&chave, &valor).unwrap();
        assert_eq!(decodificar_put(&p).unwrap(), (chave, valor));
    }

    #[test]
    fn scan_e_pagina_ida_e_volta() {
        let p = codificar_scan(7, 2);
        assert_eq!(decodificar_scan(&p).unwrap(), (7, 2));
        let itens = vec![(b"a".to_vec(), b"1".to_vec()), (b"b".to_vec(), vec![0, 1])];
        let p = codificar_pagina(9, &itens).unwrap();
        assert_eq!(decodificar_pagina(&p).unwrap(), (9, itens));
    }

    #[test]
    fn handshake_ida_e_volta() {
        let (min, max) = decodificar_hello(&codificar_hello(1, 2)).unwrap();
        assert_eq!((min, max), (1, 2));
        assert_eq!(
            decodificar_welcome(&codificar_welcome(1, 65536)).unwrap(),
            (1, 65536)
        );
        let erro = decodificar_hello(&[2, 1]).unwrap_err();
        assert_eq!(
            erro,
            ErroCodec::PayloadInvalido("faixa de versao invertida")
        );
    }
}
