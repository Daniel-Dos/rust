// TODO: implemente o servidor e o cliente TCP de referência do laboratório.
//
// Tarefas:
// 1. Crie `Armazem` com BTreeMap protegido por Mutex para SCAN em ordem estável.
// 2. No loop de conexão, leia em buffer de 4 KiB, alimente o Decodificador e
//    trate cada quadro com o handshake embutido.
// 3. Implemente GET (VALOR ou NAO_ENCONTRADO), PUT (OK), DELETE (OK ou
//    NAO_ENCONTRADO) e SCAN (limite 1..=64, PAGINA e proximo=0 no fim).
// 4. No cliente, mantenha Decodificador, fila de respostas já recebidas,
//    versão negociada e contador de id.
// 5. Teste em 127.0.0.1:0 na ordem descrita no laboratório.
// 6. Teste half-close enviando GET, chamando shutdown(Write) e lendo VALOR.
// 7. Adicione o binário armazem-client com put, get, delete e scan --limite N.

#![allow(dead_code, unused_imports, unused_variables)]

#[path = "passo-1-protocolo-inicial.rs"]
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
        todo!("criar o mapa compartilhado")
    }

    pub fn inserir(&self, chave: Vec<u8>, valor: Vec<u8>) {
        todo!("inserir no mapa protegido")
    }

    fn responder(&self, quadro: &Quadro, versao: u8) -> Quadro {
        todo!("atender GET, PUT, DELETE e SCAN")
    }
}

fn atender(mut stream: TcpStream, armazem: Armazem) {
    todo!("ler quadros, fazer handshake e responder até EOF ou erro")
}

/// Sobe o servidor em uma porta efêmera e devolve o endereço.
pub fn iniciar_servidor(armazem: Armazem) -> SocketAddr {
    todo!("vincular 127.0.0.1:0 e aceitar conexões em threads")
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
        todo!("conectar com timeout de leitura")
    }

    pub fn enviar(&mut self, quadro: &Quadro) -> std::io::Result<()> {
        todo!("codificar e escrever o quadro inteiro")
    }

    pub fn receber(&mut self) -> Result<Quadro, String> {
        todo!("consumir pendentes ou ler mais bytes do socket")
    }

    pub fn handshake(&mut self, minima: u8, maxima: u8) -> Result<u8, String> {
        todo!("enviar HELLO e interpretar WELCOME ou ERRO")
    }

    pub fn pedir(&mut self, opcode: u8, payload: Vec<u8>) -> Result<Quadro, String> {
        todo!("incrementar id, enviar e receber a resposta")
    }
}

fn principal() {
    todo!("demonstração com PUT, GET, SCAN, half-close e versão recusada")
}

fn main() {
    principal();
}
