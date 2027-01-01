//! Passo 3 do laboratório: servidor TCP e cliente binário de referência.
//!
//! Usa `std::net` e uma thread por conexão para manter o foco no protocolo.
//! No workspace do curso, o mesmo loop roda sobre o `armazem-runtime`.
//!
//! Rodar a demonstração: `rustc --edition 2024 passo-3-servidor-solucao.rs`
//! Rodar os testes: `rustc --edition 2024 --test passo-3-servidor-solucao.rs`

#![allow(dead_code)]

#[path = "passo-1-protocolo-solucao.rs"]
mod protocolo;

use protocolo::*;
use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const MAX_SCAN: u16 = 64;

#[derive(Clone, Default)]
pub struct Armazem {
    dados: Arc<Mutex<BTreeMap<Vec<u8>, Vec<u8>>>>,
}

impl Armazem {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn inserir(&self, chave: Vec<u8>, valor: Vec<u8>) {
        self.dados.lock().unwrap().insert(chave, valor);
    }

    fn responder(&self, quadro: &Quadro, versao: u8) -> Quadro {
        let id = quadro.id;
        let erro = |codigo: u16, msg: &str| {
            Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, msg))
        };
        let mut mapa = self.dados.lock().unwrap();
        match quadro.opcode {
            opcode::GET => match decodificar_chave(&quadro.payload) {
                Ok(chave) => match mapa.get(&chave) {
                    Some(valor) => Quadro::novo(
                        versao,
                        opcode::VALOR,
                        id,
                        codificar_valor(valor).unwrap(),
                    ),
                    None => erro(codigo_erro::NAO_ENCONTRADO, "chave nao encontrada"),
                },
                Err(_) => erro(codigo_erro::PAYLOAD_INVALIDO, "payload de GET invalido"),
            },
            opcode::PUT => match decodificar_put(&quadro.payload) {
                Ok((chave, valor)) => {
                    mapa.insert(chave, valor);
                    Quadro::novo(versao, opcode::OK, id, Vec::new())
                }
                Err(_) => erro(codigo_erro::PAYLOAD_INVALIDO, "payload de PUT invalido"),
            },
            opcode::DELETE => match decodificar_chave(&quadro.payload) {
                Ok(chave) => {
                    if mapa.remove(&chave).is_some() {
                        Quadro::novo(versao, opcode::OK, id, Vec::new())
                    } else {
                        erro(codigo_erro::NAO_ENCONTRADO, "chave nao encontrada")
                    }
                }
                Err(_) => erro(codigo_erro::PAYLOAD_INVALIDO, "payload de DELETE invalido"),
            },
            opcode::SCAN => match decodificar_scan(&quadro.payload) {
                Ok((cursor, limite)) if (1..=MAX_SCAN).contains(&limite) => {
                    let inicio = cursor as usize;
                    let itens: Vec<(Vec<u8>, Vec<u8>)> = mapa
                        .iter()
                        .skip(inicio)
                        .take(limite as usize)
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    let consumidos = itens.len();
                    let proximo = if inicio + consumidos < mapa.len() {
                        (inicio + consumidos) as u32
                    } else {
                        0
                    };
                    match codificar_pagina(proximo, &itens) {
                        Ok(p) => Quadro::novo(versao, opcode::PAGINA, id, p),
                        Err(_) => erro(codigo_erro::QUADRO_GRANDE, "pagina grande demais"),
                    }
                }
                Ok(_) => erro(codigo_erro::LIMITE_INVALIDO, "limite fora de 1..=64"),
                Err(_) => erro(codigo_erro::PAYLOAD_INVALIDO, "payload de SCAN invalido"),
            },
            _ => erro(codigo_erro::OPCODE_DESCONHECIDO, "opcode desconhecido"),
        }
    }
}

fn atender(mut stream: TcpStream, armazem: Armazem) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1000)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1000)));
    let mut dec = Decodificador::novo();
    let mut versao_negociada: Option<u8> = None;
    let mut buf = [0u8; 4096];

    'conexao: loop {
        let lidos = match stream.read(&mut buf) {
            Ok(0) => {
                if dec.pendentes() > 0 {
                    // EOF no meio de um quadro: avisa e encerra.
                    let id = 0;
                    let q = Quadro::novo(
                        versao_negociada.unwrap_or(0),
                        opcode::ERRO,
                        id,
                        codificar_erro(codigo_erro::PAYLOAD_INVALIDO, "quadro truncado"),
                    );
                    if let Ok(bytes) = q.codificar() {
                        let _ = stream.write_all(&bytes);
                    }
                }
                break;
            }
            Ok(n) => n,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                // Timeout de ociosidade: uma conexão parada não segura thread.
                break;
            }
            Err(_) => break,
        };

        let quadros = match dec.alimentar(&buf[..lidos]) {
            Ok(q) => q,
            Err(erro) => {
                let v = versao_negociada.unwrap_or(0);
                let q = Quadro::novo(
                    v,
                    opcode::ERRO,
                    0,
                    codificar_erro(codigo_erro::PAYLOAD_INVALIDO, &erro.to_string()),
                );
                if let Ok(bytes) = q.codificar() {
                    let _ = stream.write_all(&bytes);
                }
                break;
            }
        };

        for quadro in quadros {
            let resposta = match versao_negociada {
                None => {
                    if quadro.opcode != opcode::HELLO || quadro.versao != versao::HANDSHAKE {
                        let q = Quadro::novo(
                            0,
                            opcode::ERRO,
                            quadro.id,
                            codificar_erro(
                                codigo_erro::HANDSHAKE_OBRIGATORIO,
                                "envie HELLO primeiro",
                            ),
                        );
                        let _ = q.codificar().map(|b| stream.write_all(&b));
                        break 'conexao;
                    }
                    let faixa = decodificar_hello(&quadro.payload).unwrap_or((0, 0));
                    let menor = faixa.0.max(versao::MINIMA);
                    let maior = faixa.1.min(versao::MAXIMA);
                    if menor > maior {
                        let q = Quadro::novo(
                            0,
                            opcode::ERRO,
                            quadro.id,
                            codificar_erro(
                                codigo_erro::VERSAO_NAO_SUPORTADA,
                                "servidor suporta a versao 1",
                            ),
                        );
                        let _ = q.codificar().map(|b| stream.write_all(&b));
                        break 'conexao;
                    }
                    versao_negociada = Some(maior);
                    Quadro::novo(
                        maior,
                        opcode::WELCOME,
                        quadro.id,
                        codificar_welcome(maior, MAX_QUADRO as u32),
                    )
                }
                Some(v) => {
                    if quadro.versao != v {
                        let q = Quadro::novo(
                            v,
                            opcode::ERRO,
                            quadro.id,
                            codificar_erro(codigo_erro::PAYLOAD_INVALIDO, "versao errada"),
                        );
                        let _ = q.codificar().map(|b| stream.write_all(&b));
                        break 'conexao;
                    }
                    armazem.responder(&quadro, v)
                }
            };
            match resposta.codificar() {
                Ok(bytes) => {
                    if stream.write_all(&bytes).is_err() {
                        break 'conexao;
                    }
                }
                Err(_) => break 'conexao,
            }
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

/// Sobe o servidor em uma porta efêmera e devolve o endereço.
pub fn iniciar_servidor(armazem: Armazem) -> SocketAddr {
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = ouvinte.local_addr().unwrap();
    thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            let armazem = armazem.clone();
            thread::spawn(move || atender(conexao, armazem));
        }
    });
    endereco
}

/// Cliente mínimo: mantém o decodificador e os quadros que chegaram junto.
pub struct Cliente {
    stream: TcpStream,
    dec: Decodificador,
    pendentes: VecDeque<Quadro>,
    proximo_id: u32,
}

impl Cliente {
    pub fn conectar(endereco: SocketAddr) -> std::io::Result<Self> {
        let stream = TcpStream::connect(endereco)?;
        stream.set_read_timeout(Some(Duration::from_millis(1000)))?;
        Ok(Self {
            stream,
            dec: Decodificador::novo(),
            pendentes: VecDeque::new(),
            proximo_id: 1,
        })
    }

    pub fn enviar(&mut self, quadro: &Quadro) -> std::io::Result<()> {
        self.stream.write_all(&quadro.codificar().unwrap())
    }

    pub fn receber(&mut self) -> Result<Quadro, String> {
        loop {
            if let Some(q) = self.pendentes.pop_front() {
                return Ok(q);
            }
            let mut buf = [0u8; 4096];
            match self.stream.read(&mut buf) {
                Ok(0) => return Err("servidor fechou a conexao".into()),
                Ok(n) => {
                    let quadros = self.dec.alimentar(&buf[..n]).map_err(|e| e.to_string())?;
                    self.pendentes.extend(quadros);
                }
                Err(e) => return Err(format!("falha ao ler: {e}")),
            }
        }
    }

    pub fn handshake(&mut self, minima: u8, maxima: u8) -> Result<u8, String> {
        let hello = Quadro::novo(
            versao::HANDSHAKE,
            opcode::HELLO,
            self.proximo_id,
            codificar_hello(minima, maxima),
        );
        self.proximo_id += 1;
        self.enviar(&hello).map_err(|e| e.to_string())?;
        let resposta = self.receber()?;
        if resposta.opcode == opcode::WELCOME {
            Ok(resposta.versao)
        } else {
            let (codigo, msg) = decodificar_erro(&resposta.payload).map_err(|e| e.to_string())?;
            Err(format!("erro {codigo}: {msg}"))
        }
    }

    pub fn pedir(&mut self, opcode: u8, payload: Vec<u8>) -> Result<Quadro, String> {
        let versao = 1;
        let id = self.proximo_id;
        self.proximo_id += 1;
        self.enviar(&Quadro::novo(versao, opcode, id, payload))
            .map_err(|e| e.to_string())?;
        self.receber()
    }
}

fn principal() {
    let armazem = Armazem::novo();
    let endereco = iniciar_servidor(armazem);
    println!("servidor em {endereco}");

    let mut cliente = Cliente::conectar(endereco).unwrap();
    println!("handshake: versao {}", cliente.handshake(1, 3).unwrap());

    let put = cliente
        .pedir(opcode::PUT, codificar_put(b"sku-1", b"abc").unwrap())
        .unwrap();
    println!("PUT -> opcode {:#04x}", put.opcode);

    let get = cliente
        .pedir(opcode::GET, codificar_chave(b"sku-1").unwrap())
        .unwrap();
    println!(
        "GET -> {:?}",
        String::from_utf8_lossy(&decodificar_valor(&get.payload).unwrap())
    );

    let scan = cliente
        .pedir(opcode::SCAN, codificar_scan(0, 10))
        .unwrap();
    let (proximo, itens) = decodificar_pagina(&scan.payload).unwrap();
    println!("SCAN -> {} item(ns), proximo={proximo}", itens.len());

    // Half-close: avisa que não envia mais requisições e ainda lê a resposta.
    let id = cliente.proximo_id;
    cliente.enviar(&Quadro::novo(1, opcode::GET, id, codificar_chave(b"sku-1").unwrap())).unwrap();
    cliente.stream.shutdown(Shutdown::Write).unwrap();
    println!("apos half-close, GET ainda responde opcode {:#04x}", cliente.receber().unwrap().opcode);

    // Versão sem interseção é recusada com erro estruturado.
    let mut antigo = Cliente::conectar(endereco).unwrap();
    println!("cliente 9..=9: {:?}", antigo.handshake(9, 9));
}

fn main() {
    principal();
}

#[cfg(test)]
mod testes {
    use super::*;

    fn texto(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    #[test]
    fn fluxo_completo_com_pipeline_e_paginacao() {
        let armazem = Armazem::novo();
        armazem.inserir(b"a".to_vec(), b"1".to_vec());
        armazem.inserir(b"b".to_vec(), b"2".to_vec());
        armazem.inserir(b"c".to_vec(), b"3".to_vec());
        let endereco = iniciar_servidor(armazem);
        let mut c = Cliente::conectar(endereco).unwrap();
        assert_eq!(c.handshake(1, 2).unwrap(), 1);

        // Três requisições em pipeline antes de ler a primeira resposta.
        c.enviar(&Quadro::novo(1, opcode::GET, 10, codificar_chave(b"a").unwrap())).unwrap();
        c.enviar(&Quadro::novo(1, opcode::GET, 11, codificar_chave(b"nao-existe").unwrap())).unwrap();
        c.enviar(&Quadro::novo(1, opcode::PUT, 12, codificar_put(b"d", b"4").unwrap())).unwrap();
        let r1 = c.receber().unwrap();
        let r2 = c.receber().unwrap();
        let r3 = c.receber().unwrap();
        assert_eq!((r1.id, r1.opcode), (10, opcode::VALOR));
        assert_eq!(decodificar_valor(&r1.payload).unwrap(), b"1");
        assert_eq!((r2.id, r2.opcode), (11, opcode::ERRO));
        assert_eq!(decodificar_erro(&r2.payload).unwrap().0, codigo_erro::NAO_ENCONTRADO);
        assert_eq!((r3.id, r3.opcode), (12, opcode::OK));

        // SCAN pagina de 2 em 2 até proximo == 0.
        let mut cursor = 0;
        let mut chaves = Vec::new();
        loop {
            let r = c.pedir(opcode::SCAN, codificar_scan(cursor, 2)).unwrap();
            assert_eq!(r.opcode, opcode::PAGINA);
            let (proximo, itens) = decodificar_pagina(&r.payload).unwrap();
            chaves.extend(itens.into_iter().map(|(k, _)| texto(&k)));
            if proximo == 0 {
                break;
            }
            cursor = proximo;
        }
        assert_eq!(chaves, ["a", "b", "c", "d"]);

        let rem = c.pedir(opcode::DELETE, codificar_chave(b"a").unwrap()).unwrap();
        assert_eq!(rem.opcode, opcode::OK);
        let sumiu = c.pedir(opcode::DELETE, codificar_chave(b"a").unwrap()).unwrap();
        assert_eq!(decodificar_erro(&sumiu.payload).unwrap().0, codigo_erro::NAO_ENCONTRADO);
    }

    #[test]
    fn erro_de_versao_e_handshake_obrigatorio() {
        let endereco = iniciar_servidor(Armazem::novo());

        let mut c = Cliente::conectar(endereco).unwrap();
        let erro = c.handshake(9, 9).unwrap_err();
        assert!(erro.starts_with("erro 2:"), "esperava codigo de versao, veio {erro}");

        let mut c = Cliente::conectar(endereco).unwrap();
        c.enviar(&Quadro::novo(1, opcode::GET, 1, codificar_chave(b"k").unwrap())).unwrap();
        let r = c.receber().unwrap();
        assert_eq!(r.opcode, opcode::ERRO);
        assert_eq!(decodificar_erro(&r.payload).unwrap().0, codigo_erro::HANDSHAKE_OBRIGATORIO);
    }

    #[test]
    fn half_close_ainda_recebe_a_resposta() {
        let armazem = Armazem::novo();
        armazem.inserir(b"k".to_vec(), b"v".to_vec());
        let endereco = iniciar_servidor(armazem);
        let mut c = Cliente::conectar(endereco).unwrap();
        c.handshake(1, 1).unwrap();
        c.enviar(&Quadro::novo(1, opcode::GET, 7, codificar_chave(b"k").unwrap())).unwrap();
        c.stream.shutdown(Shutdown::Write).unwrap();
        let r = c.receber().unwrap();
        assert_eq!(r.id, 7);
        assert_eq!(decodificar_valor(&r.payload).unwrap(), b"v");
    }
}
