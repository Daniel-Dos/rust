//! Cliente síncrono do protocolo binário do `armazem`.
//!
//! Mantém o decodificador incremental, uma fila de respostas já recebidas, a
//! versão negociada e o próximo `id`. O socket usa `std::net`; o codec é o
//! mesmo `armazem-proto` que o servidor assíncrono usa.

use std::collections::VecDeque;
use std::fmt;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use armazem_proto::*;

pub const TIMEOUT_PADRAO: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum ErroCliente {
    Io(io::Error),
    Codec(ErroCodec),
    Servidor { codigo: u16, mensagem: String },
    Protocolo(String),
}

impl fmt::Display for ErroCliente {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(erro) => write!(formatter, "erro de I/O: {erro}"),
            Self::Codec(erro) => write!(formatter, "erro de protocolo: {erro}"),
            Self::Servidor { codigo, mensagem } => {
                write!(formatter, "servidor respondeu erro {codigo}: {mensagem}")
            }
            Self::Protocolo(detalhe) => write!(formatter, "resposta fora do contrato: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroCliente {}

impl From<io::Error> for ErroCliente {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<ErroCodec> for ErroCliente {
    fn from(erro: ErroCodec) -> Self {
        Self::Codec(erro)
    }
}

pub struct Cliente {
    stream: TcpStream,
    dec: Decodificador,
    pendentes: VecDeque<Quadro>,
    proximo_id: u32,
    versao: Option<u8>,
    traceparent: Option<String>,
}

impl Cliente {
    pub fn conectar(endereco: impl ToSocketAddrs) -> Result<Self, ErroCliente> {
        Self::conectar_com_timeout(endereco, TIMEOUT_PADRAO)
    }

    pub fn conectar_com_timeout(
        endereco: impl ToSocketAddrs,
        timeout: Duration,
    ) -> Result<Self, ErroCliente> {
        let stream = TcpStream::connect(endereco)?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        Ok(Self {
            stream,
            dec: Decodificador::novo(),
            pendentes: VecDeque::new(),
            proximo_id: 1,
            versao: None,
            traceparent: None,
        })
    }

    pub fn endereco_local(&self) -> io::Result<SocketAddr> {
        self.stream.local_addr()
    }

    pub fn versao(&self) -> Option<u8> {
        self.versao
    }

    /// Define o `traceparent` W3C enviado nas próximas requisições.
    pub fn definir_traceparent(&mut self, traceparent: Option<&str>) {
        self.traceparent = traceparent.map(ToOwned::to_owned);
    }

    fn enviar(&mut self, quadro: &Quadro) -> Result<(), ErroCliente> {
        let bytes = quadro.codificar()?;
        self.stream.write_all(&bytes)?;
        Ok(())
    }

    fn receber(&mut self) -> Result<Quadro, ErroCliente> {
        loop {
            if let Some(quadro) = self.pendentes.pop_front() {
                return Ok(quadro);
            }
            let mut buffer = [0u8; 4096];
            let lidos = self.stream.read(&mut buffer)?;
            if lidos == 0 {
                return Err(ErroCliente::Protocolo(
                    "servidor fechou a conexão antes de responder".to_owned(),
                ));
            }
            let quadros = self.dec.alimentar(&buffer[..lidos])?;
            self.pendentes.extend(quadros);
        }
    }

    /// Envia `HELLO` com a faixa aceita e devolve a versão escolhida.
    pub fn handshake(&mut self, minima: u8, maxima: u8) -> Result<u8, ErroCliente> {
        let id = self.proximo_id;
        self.proximo_id += 1;
        let hello = Quadro::novo(
            versao::HANDSHAKE,
            opcode::HELLO,
            id,
            codificar_hello(minima, maxima),
        );
        self.enviar(&hello)?;
        let resposta = self.receber()?;
        if resposta.id != id {
            return Err(ErroCliente::Protocolo(format!(
                "resposta id {} para HELLO id {id}",
                resposta.id
            )));
        }
        if resposta.opcode == opcode::ERRO {
            let (codigo, mensagem) = decodificar_erro(&resposta.payload)?;
            return Err(ErroCliente::Servidor { codigo, mensagem });
        }
        if resposta.opcode != opcode::WELCOME {
            return Err(ErroCliente::Protocolo(format!(
                "esperava WELCOME, veio opcode {:#04x}",
                resposta.opcode
            )));
        }
        let (versao_escolhida, _max_quadro) = decodificar_welcome(&resposta.payload)?;
        if resposta.versao != versao_escolhida {
            return Err(ErroCliente::Protocolo(
                "versão do cabeçalho difere da versão do WELCOME".to_owned(),
            ));
        }
        self.versao = Some(versao_escolhida);
        Ok(versao_escolhida)
    }

    fn pedir(&mut self, opcode: u8, payload: Vec<u8>) -> Result<Quadro, ErroCliente> {
        let versao = self
            .versao
            .ok_or_else(|| ErroCliente::Protocolo("handshake ainda não foi feito".to_owned()))?;
        let id = self.proximo_id;
        self.proximo_id += 1;
        let mut quadro = Quadro::novo(versao, opcode, id, payload);
        if let Some(traceparent) = &self.traceparent {
            quadro.payload = anexar_trace(quadro.payload, traceparent)?;
            quadro.flags |= FLAG_TRACE;
        }
        self.enviar(&quadro)?;
        let resposta = self.receber()?;
        if resposta.id != id || resposta.versao != versao {
            return Err(ErroCliente::Protocolo(format!(
                "resposta id={} versao={} para pedido id={id} versao={versao}",
                resposta.id, resposta.versao
            )));
        }
        if resposta.opcode == opcode::ERRO {
            let (codigo, mensagem) = decodificar_erro(&resposta.payload)?;
            return Err(ErroCliente::Servidor { codigo, mensagem });
        }
        Ok(resposta)
    }

    pub fn inserir(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), ErroCliente> {
        let resposta = self.pedir(opcode::PUT, codificar_put(chave, valor)?)?;
        if resposta.opcode != opcode::OK {
            return Err(ErroCliente::Protocolo(format!(
                "esperava OK, veio opcode {:#04x}",
                resposta.opcode
            )));
        }
        Ok(())
    }

    /// Devolve `None` quando o servidor responde `NAO_ENCONTRADO`.
    pub fn obter(&mut self, chave: &[u8]) -> Result<Option<Vec<u8>>, ErroCliente> {
        match self.pedir(opcode::GET, codificar_chave(chave)?) {
            Ok(resposta) if resposta.opcode == opcode::VALOR => {
                Ok(Some(decodificar_valor(&resposta.payload)?))
            }
            Ok(resposta) => Err(ErroCliente::Protocolo(format!(
                "esperava VALOR, veio opcode {:#04x}",
                resposta.opcode
            ))),
            Err(ErroCliente::Servidor { codigo, .. }) if codigo == codigo_erro::NAO_ENCONTRADO => {
                Ok(None)
            }
            Err(erro) => Err(erro),
        }
    }

    /// Devolve `false` quando a chave não existia.
    pub fn remover(&mut self, chave: &[u8]) -> Result<bool, ErroCliente> {
        match self.pedir(opcode::DELETE, codificar_chave(chave)?) {
            Ok(resposta) if resposta.opcode == opcode::OK => Ok(true),
            Ok(resposta) => Err(ErroCliente::Protocolo(format!(
                "esperava OK, veio opcode {:#04x}",
                resposta.opcode
            ))),
            Err(ErroCliente::Servidor { codigo, .. }) if codigo == codigo_erro::NAO_ENCONTRADO => {
                Ok(false)
            }
            Err(erro) => Err(erro),
        }
    }

    /// Enfileira uma importação no servidor (requer protocolo v2).
    pub fn importar(&mut self, chave: &[u8], valor: &[u8]) -> Result<(), ErroCliente> {
        let resposta = self.pedir(opcode::IMPORT, codificar_put(chave, valor)?)?;
        if resposta.opcode != opcode::OK {
            return Err(ErroCliente::Protocolo(format!(
                "esperava OK, veio opcode {:#04x}",
                resposta.opcode
            )));
        }
        Ok(())
    }

    fn pedir_texto(&mut self, opcode: u8) -> Result<String, ErroCliente> {
        let resposta = self.pedir(opcode, Vec::new())?;
        if resposta.opcode != opcode::OK {
            return Err(ErroCliente::Protocolo(format!(
                "esperava OK, veio opcode {:#04x}",
                resposta.opcode
            )));
        }
        String::from_utf8(resposta.payload)
            .map_err(|_| ErroCliente::Protocolo("resposta textual nao e UTF-8".to_owned()))
    }

    /// Consulta o estado de saúde no servidor (requer protocolo v2).
    pub fn health(&mut self) -> Result<String, ErroCliente> {
        self.pedir_texto(opcode::HEALTH)
    }

    /// Consulta readiness e liveness (requer protocolo v2).
    pub fn ready(&mut self) -> Result<String, ErroCliente> {
        self.pedir_texto(opcode::READY)
    }

    /// Consulta as métricas no formato Prometheus (requer protocolo v2).
    pub fn metrics(&mut self) -> Result<String, ErroCliente> {
        self.pedir_texto(opcode::METRICS)
    }

    /// Inicia o experimento de caos padrão no servidor (requer protocolo v2).
    pub fn iniciar_caos(&mut self) -> Result<String, ErroCliente> {
        self.pedir_texto(opcode::CAOS_INICIAR)
    }

    /// Encerra o experimento de caos e devolve o resultado (requer protocolo v2).
    pub fn parar_caos(&mut self) -> Result<String, ErroCliente> {
        self.pedir_texto(opcode::CAOS_PARAR)
    }

    /// Uma página de `SCAN`: devolve o próximo cursor (`0` no fim) e os itens.
    pub fn scan(&mut self, cursor: u32, limite: u16) -> Result<PaginaDecodificada, ErroCliente> {
        let resposta = self.pedir(opcode::SCAN, codificar_scan(cursor, limite))?;
        if resposta.opcode != opcode::PAGINA {
            return Err(ErroCliente::Protocolo(format!(
                "esperava PAGINA, veio opcode {:#04x}",
                resposta.opcode
            )));
        }
        Ok(decodificar_pagina(&resposta.payload)?)
    }

    /// Percorre todas as páginas. O limite de páginas evita laço infinito
    /// diante de um servidor que devolva o mesmo cursor.
    pub fn scan_tudo(&mut self, limite: u16) -> Result<Vec<ItemScan>, ErroCliente> {
        let mut cursor = 0;
        let mut todos = Vec::new();
        for _ in 0..1_000 {
            let (proximo, itens) = self.scan(cursor, limite)?;
            todos.extend(itens);
            if proximo == 0 {
                return Ok(todos);
            }
            if proximo == cursor {
                return Err(ErroCliente::Protocolo(
                    "cursor não avançou entre páginas".to_owned(),
                ));
            }
            cursor = proximo;
        }
        Err(ErroCliente::Protocolo("páginas demais no SCAN".to_owned()))
    }
}
