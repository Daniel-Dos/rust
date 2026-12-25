//! Reactor `mio`: registra um listener, recebe o evento de aceitação, registra
//! o stream aceito e só lê quando o reactor avisa que há dados.
//!
//! Dependência: `mio = { version = "1.2", features = ["net", "os-poll"] }`.

use std::io::{Read, Write};
use std::net::TcpStream as StdTcpStream;
use std::thread;
use std::time::Duration;

use mio::net::TcpListener;
use mio::{Events, Interest, Poll, Token};

fn main() {
    let mut poll = Poll::new().expect("cria poll");
    let mut eventos = Events::with_capacity(8);
    let mut listener =
        TcpListener::bind("127.0.0.1:0".parse().expect("endereco")).expect("bind");
    let endereco = listener.local_addr().expect("endereco local");
    poll.registry()
        .register(&mut listener, Token(1), Interest::READABLE)
        .expect("registra listener");

    let cliente = thread::spawn(move || {
        let mut stream = StdTcpStream::connect(endereco).expect("conecta");
        stream.write_all(b"ping").expect("escreve");
        stream
    });

    let mut stream_aceito = None;
    let mut lidos = 0;
    let mut resposta = Vec::new();

    while lidos < 4 {
        poll.poll(&mut eventos, Some(Duration::from_secs(2)))
            .expect("espera eventos");
        let mut aceitou = false;
        let mut leu = false;
        for evento in &eventos {
            match evento.token() {
                Token(1) => {
                    let (mut stream, _endereco) = listener.accept().expect("aceita");
                    poll.registry()
                        .register(&mut stream, Token(2), Interest::READABLE)
                        .expect("registra stream");
                    stream_aceito = Some(stream);
                    aceitou = true;
                }
                Token(2) => {
                    let mut buffer = [0_u8; 8];
                    let n = stream_aceito
                        .as_mut()
                        .expect("stream aceito")
                        .read(&mut buffer)
                        .expect("le");
                    resposta.extend_from_slice(&buffer[..n]);
                    lidos += n;
                    leu = true;
                }
                _ => {}
            }
        }
        if aceitou {
            println!("evento=aceitacao");
        }
        if leu {
            println!("evento=leitura");
        }
    }

    let cliente = cliente.join().expect("thread cliente");
    drop(cliente);
    println!("bytes={}", String::from_utf8_lossy(&resposta));
}
