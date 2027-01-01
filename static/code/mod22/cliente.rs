//! Cliente mínimo do protocolo binário: handshake, ids e fila de respostas.
//!
//! O `Cliente` depende só de `Read + Write`, não de `TcpStream`. A mesma
//! estrutura roda sobre socket real (como no `armazem-client`) ou sobre um
//! fluxo simulado, que aqui entrega as respostas em pedaços controlados para
//! provar que um `read` pode trazer meia resposta ou várias.

use std::collections::VecDeque;
use std::io::{self, Read, Write};

const MAGIC: [u8; 4] = *b"ARMZ";
const TAM_CABECALHO: usize = 16;
const MAX_QUADRO: usize = 1024 * 1024;
const MAX_PAYLOAD: usize = MAX_QUADRO - TAM_CABECALHO;

const VERSAO_HANDSHAKE: u8 = 0;
const VERSAO_V1: u8 = 1;
const OP_HELLO: u8 = 0x01;
const OP_WELCOME: u8 = 0x02;
const OP_GET: u8 = 0x10;
const OP_PUT: u8 = 0x11;
const OP_OK: u8 = 0x80;
const OP_VALOR: u8 = 0x81;

#[derive(Debug, PartialEq, Eq)]
struct Quadro {
    versao: u8,
    opcode: u8,
    flags: u16,
    id: u32,
    payload: Vec<u8>,
}

impl Quadro {
    fn novo(versao: u8, opcode: u8, id: u32, payload: Vec<u8>) -> Self {
        Self {
            versao,
            opcode,
            flags: 0,
            id,
            payload,
        }
    }

    fn codificar(&self) -> Result<Vec<u8>, &'static str> {
        if self.payload.len() > MAX_PAYLOAD {
            return Err("payload grande demais");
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

#[derive(Default)]
struct Decodificador {
    buf: Vec<u8>,
}

impl Decodificador {
    fn alimentar(&mut self, bytes: &[u8]) -> Result<Vec<Quadro>, &'static str> {
        self.buf.extend_from_slice(bytes);
        let mut saida = Vec::new();
        let mut usado = 0;
        loop {
            let resto = &self.buf[usado..];
            if resto.len() < TAM_CABECALHO {
                break;
            }
            if resto[..4] != MAGIC {
                return Err("magic invalido");
            }
            let tamanho = u32::from_be_bytes(resto[12..16].try_into().unwrap()) as usize;
            if tamanho > MAX_PAYLOAD {
                return Err("quadro grande demais");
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
}

fn codificar_chave(chave: &[u8]) -> Result<Vec<u8>, String> {
    let tamanho = u16::try_from(chave.len()).map_err(|_| "chave longa demais")?;
    let mut payload = Vec::with_capacity(2 + chave.len());
    payload.extend_from_slice(&tamanho.to_be_bytes());
    payload.extend_from_slice(chave);
    Ok(payload)
}

fn codificar_put(chave: &[u8], valor: &[u8]) -> Result<Vec<u8>, String> {
    let mut payload = codificar_chave(chave)?;
    let tamanho = u32::try_from(valor.len()).map_err(|_| "valor grande demais")?;
    payload.extend_from_slice(&tamanho.to_be_bytes());
    payload.extend_from_slice(valor);
    Ok(payload)
}

fn decodificar_valor(payload: &[u8]) -> Result<Vec<u8>, String> {
    if payload.len() < 4 {
        return Err("payload de VALOR curto".to_owned());
    }
    let tamanho = u32::from_be_bytes(payload[..4].try_into().unwrap()) as usize;
    let valor = &payload[4..];
    if valor.len() != tamanho {
        return Err("tamanho do valor nao bate".to_owned());
    }
    Ok(valor.to_vec())
}

fn decodificar_welcome(payload: &[u8]) -> Result<(u8, u32), String> {
    if payload.len() != 5 {
        return Err("payload de WELCOME invalido".to_owned());
    }
    let versao = payload[0];
    let max_quadro = u32::from_be_bytes(payload[1..5].try_into().unwrap());
    Ok((versao, max_quadro))
}

struct Cliente<F> {
    fluxo: F,
    dec: Decodificador,
    pendentes: VecDeque<Quadro>,
    proximo_id: u32,
    versao: Option<u8>,
}

impl<F: Read + Write> Cliente<F> {
    fn novo(fluxo: F) -> Self {
        Self {
            fluxo,
            dec: Decodificador::default(),
            pendentes: VecDeque::new(),
            proximo_id: 1,
            versao: None,
        }
    }

    fn enviar(&mut self, quadro: &Quadro) -> Result<(), String> {
        let bytes = quadro.codificar().map_err(str::to_owned)?;
        self.fluxo
            .write_all(&bytes)
            .map_err(|erro| format!("falha ao enviar: {erro}"))
    }

    fn receber(&mut self) -> Result<Quadro, String> {
        loop {
            if let Some(quadro) = self.pendentes.pop_front() {
                return Ok(quadro);
            }
            let mut buffer = [0u8; 32];
            let lidos = self
                .fluxo
                .read(&mut buffer)
                .map_err(|erro| format!("falha ao receber: {erro}"))?;
            if lidos == 0 {
                return Err("servidor fechou antes de responder".to_owned());
            }
            let quadros = self
                .dec
                .alimentar(&buffer[..lidos])
                .map_err(str::to_owned)?;
            self.pendentes.extend(quadros);
        }
    }

    fn handshake(&mut self, minima: u8, maxima: u8) -> Result<u8, String> {
        let id = self.proximo_id;
        self.proximo_id += 1;
        let hello = Quadro::novo(VERSAO_HANDSHAKE, OP_HELLO, id, vec![minima, maxima]);
        self.enviar(&hello)?;

        let resposta = self.receber()?;
        if resposta.id != id {
            return Err(format!("resposta id {} para HELLO id {id}", resposta.id));
        }
        if resposta.opcode != OP_WELCOME {
            return Err(format!("esperava WELCOME, veio {:#04x}", resposta.opcode));
        }
        let (versao, max_quadro) = decodificar_welcome(&resposta.payload)?;
        if resposta.versao != versao {
            return Err("versao do cabecalho difere do WELCOME".to_owned());
        }
        if max_quadro as usize > MAX_QUADRO {
            return Err("servidor anunciou quadro maior que o cliente aceita".to_owned());
        }
        self.versao = Some(versao);
        Ok(versao)
    }

    fn pedir(&mut self, opcode: u8, payload: Vec<u8>) -> Result<Quadro, String> {
        let versao = self
            .versao
            .ok_or_else(|| "handshake ainda nao foi feito".to_owned())?;
        let id = self.proximo_id;
        self.proximo_id += 1;
        let pedido = Quadro::novo(versao, opcode, id, payload);
        self.enviar(&pedido)?;

        let resposta = self.receber()?;
        if resposta.id != id || resposta.versao != versao {
            return Err(format!(
                "resposta id={} versao={} para pedido id={id} versao={versao}",
                resposta.id, resposta.versao
            ));
        }
        Ok(resposta)
    }

    fn put(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), String> {
        let resposta = self.pedir(OP_PUT, codificar_put(chave, valor)?)?;
        if resposta.opcode != OP_OK {
            return Err(format!("esperava OK, veio {:#04x}", resposta.opcode));
        }
        Ok(())
    }

    fn get(&mut self, chave: &[u8]) -> Result<Vec<u8>, String> {
        let resposta = self.pedir(OP_GET, codificar_chave(chave)?)?;
        if resposta.opcode != OP_VALOR {
            return Err(format!("esperava VALOR, veio {:#04x}", resposta.opcode));
        }
        decodificar_valor(&resposta.payload)
    }
}

/// Fluxo simulado: entrega `respostas` no máximo `por_vez` bytes por `read`
/// e guarda tudo que o cliente escreveu em `enviados`.
struct FluxoFalso {
    respostas: Vec<u8>,
    pos: usize,
    por_vez: usize,
    enviados: Vec<u8>,
}

impl Read for FluxoFalso {
    fn read(&mut self, destino: &mut [u8]) -> io::Result<usize> {
        let disponivel = &self.respostas[self.pos..];
        let n = disponivel.len().min(self.por_vez).min(destino.len());
        destino[..n].copy_from_slice(&disponivel[..n]);
        self.pos += n;
        Ok(n)
    }
}

impl Write for FluxoFalso {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.enviados.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn quadro(versao: u8, opcode: u8, id: u32, payload: Vec<u8>) -> Vec<u8> {
    Quadro::novo(versao, opcode, id, payload)
        .codificar()
        .expect("payload do exemplo cabe no limite")
}

fn respostas_do_servidor() -> Vec<u8> {
    let mut welcome = vec![VERSAO_V1];
    welcome.extend_from_slice(&(MAX_QUADRO as u32).to_be_bytes());

    let mut valor = Vec::new();
    valor.extend_from_slice(&3u32.to_be_bytes());
    valor.extend_from_slice(b"abc");

    let mut respostas = quadro(VERSAO_V1, OP_WELCOME, 1, welcome);
    respostas.extend(quadro(VERSAO_V1, OP_OK, 2, Vec::new()));
    respostas.extend(quadro(VERSAO_V1, OP_VALOR, 3, valor));
    respostas
}

fn main() {
    let respostas = respostas_do_servidor();
    let tamanho = respostas.len();
    for por_vez in [3, 7, tamanho] {
        let fluxo = FluxoFalso {
            respostas: respostas.clone(),
            pos: 0,
            por_vez,
            enviados: Vec::new(),
        };
        let mut cliente = Cliente::novo(fluxo);
        let versao = cliente.handshake(1, 1).expect("handshake");
        cliente.put(b"sku-1", b"abc").expect("put");
        let valor = cliente.get(b"sku-1").expect("get");

        // Os mesmos bytes enviados pelo cliente formam quadros válidos.
        let mut dec = Decodificador::default();
        let pedidos = dec.alimentar(&cliente.fluxo.enviados).expect("pedidos");
        let ids: Vec<u32> = pedidos.iter().map(|q| q.id).collect();
        println!(
            "por_vez={por_vez:2}: versao={versao} get={:?} ids={ids:?} pendentes={}",
            String::from_utf8_lossy(&valor),
            cliente.pendentes.len()
        );
    }
}
