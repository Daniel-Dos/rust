//! Testes de integração TCP do servidor binário: handshake, operações,
//! pipeline, half-close, truncamento, quadros hostis e timeout de ociosidade.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use armazem_proto::*;
use armazem_runtime::sinal::Sinal;
use armazem_server::{Config, executar_com_sinal};

struct Cliente {
    stream: TcpStream,
    dec: Decodificador,
    pendentes: VecDeque<Quadro>,
}

impl Cliente {
    fn conectar(endereco: &str) -> Self {
        let stream = TcpStream::connect(endereco).expect("conecta");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout de leitura");
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .expect("timeout de escrita");
        Self {
            stream,
            dec: Decodificador::novo(),
            pendentes: VecDeque::new(),
        }
    }

    fn enviar(&mut self, quadro: &Quadro) {
        let bytes = quadro.codificar().expect("codifica");
        self.stream.write_all(&bytes).expect("envia");
    }

    fn enviar_bruto(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).expect("envia bytes");
    }

    fn receber(&mut self) -> Quadro {
        loop {
            if let Some(quadro) = self.pendentes.pop_front() {
                return quadro;
            }
            let mut buffer = [0u8; 4096];
            let lidos = self.stream.read(&mut buffer).expect("lê");
            assert_ne!(lidos, 0, "EOF inesperado ao esperar quadro");
            let quadros = self.dec.alimentar(&buffer[..lidos]).expect("decodifica");
            self.pendentes.extend(quadros);
        }
    }

    fn handshake(&mut self) {
        let hello = Quadro::novo(0, opcode::HELLO, 1, codificar_hello(1, 1));
        self.enviar(&hello);
        let resposta = self.receber();
        assert_eq!(resposta.opcode, opcode::WELCOME);
        assert_eq!(resposta.id, 1);
        let (versao, max_quadro) = decodificar_welcome(&resposta.payload).expect("welcome");
        assert_eq!(versao, 1);
        assert_eq!(max_quadro as usize, MAX_QUADRO);
    }

    fn codigo_de_erro(&mut self) -> u16 {
        let resposta = self.receber();
        assert_eq!(resposta.opcode, opcode::ERRO);
        let (codigo, _) = decodificar_erro(&resposta.payload).expect("erro");
        codigo
    }

    fn eof(&mut self) -> bool {
        let mut byte = [0u8; 1];
        match self.stream.read(&mut byte) {
            Ok(0) => true,
            Ok(_) => false,
            Err(_) => true,
        }
    }
}

fn iniciar(timeout: Duration) -> (String, Sinal, thread::JoinHandle<()>) {
    let (envia_endereco, recebe_endereco) = mpsc::channel();
    let sinal = Sinal::novo();
    let sinal_servidor = sinal.clone();
    let servidor = thread::spawn(move || {
        let config = Config {
            endereco: "127.0.0.1:0".to_owned(),
            shards: 2,
            timeout,
            data_dir: None,
            fsync: armazem_persist::Fsync::Sempre,
            usar_mmap: false,
            ..Config::default()
        };
        executar_com_sinal(
            config,
            move |endereco| {
                envia_endereco
                    .send(endereco.to_string())
                    .expect("envia endereço");
            },
            sinal_servidor,
        )
        .expect("servidor");
    });
    let endereco = recebe_endereco
        .recv_timeout(Duration::from_secs(2))
        .expect("servidor vinculou");
    (endereco, sinal, servidor)
}

#[test]
fn handshake_e_operacoes_funcionam() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();

    for (id, chave, valor) in [
        (2, b"sku-1".as_slice(), b"abc".as_slice()),
        (3, b"sku-2", b"def"),
        (4, b"sku-3", b"ghi"),
    ] {
        cliente.enviar(&Quadro::novo(
            1,
            opcode::PUT,
            id,
            codificar_put(chave, valor).expect("put"),
        ));
        let resposta = cliente.receber();
        assert_eq!((resposta.opcode, resposta.id), (opcode::OK, id));
    }

    cliente.enviar(&Quadro::novo(
        1,
        opcode::GET,
        5,
        codificar_chave(b"sku-1").expect("chave"),
    ));
    let resposta = cliente.receber();
    assert_eq!((resposta.opcode, resposta.id), (opcode::VALOR, 5));
    assert_eq!(decodificar_valor(&resposta.payload).expect("valor"), b"abc");

    cliente.enviar(&Quadro::novo(
        1,
        opcode::GET,
        6,
        codificar_chave(b"ausente").expect("chave"),
    ));
    assert_eq!(cliente.codigo_de_erro(), codigo_erro::NAO_ENCONTRADO);

    cliente.enviar(&Quadro::novo(1, opcode::SCAN, 7, codificar_scan(0, 2)));
    let resposta = cliente.receber();
    assert_eq!((resposta.opcode, resposta.id), (opcode::PAGINA, 7));
    let (proximo, itens) = decodificar_pagina(&resposta.payload).expect("página");
    assert_eq!(proximo, 2);
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0], (b"sku-1".to_vec(), b"abc".to_vec()));

    cliente.enviar(&Quadro::novo(1, opcode::SCAN, 8, codificar_scan(2, 2)));
    let resposta = cliente.receber();
    let (proximo, itens) = decodificar_pagina(&resposta.payload).expect("página");
    assert_eq!(proximo, 0);
    assert_eq!(itens, vec![(b"sku-3".to_vec(), b"ghi".to_vec())]);

    cliente.enviar(&Quadro::novo(
        1,
        opcode::DELETE,
        9,
        codificar_chave(b"sku-1").expect("chave"),
    ));
    assert_eq!(cliente.receber().opcode, opcode::OK);
    cliente.enviar(&Quadro::novo(
        1,
        opcode::DELETE,
        10,
        codificar_chave(b"sku-1").expect("chave"),
    ));
    assert_eq!(cliente.codigo_de_erro(), codigo_erro::NAO_ENCONTRADO);

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn pipeline_devolve_respostas_com_os_ids_corretos() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();

    for (id, chave, valor) in [(2, "a", "1"), (3, "b", "2"), (4, "c", "3")] {
        cliente.enviar(&Quadro::novo(
            1,
            opcode::PUT,
            id,
            codificar_put(chave.as_bytes(), valor.as_bytes()).expect("put"),
        ));
        assert_eq!(cliente.receber().opcode, opcode::OK);
    }

    let mut lote = Vec::new();
    for (id, chave) in [(10, "a"), (11, "b"), (12, "c")] {
        let quadro = Quadro::novo(
            1,
            opcode::GET,
            id,
            codificar_chave(chave.as_bytes()).expect("chave"),
        );
        lote.extend_from_slice(&quadro.codificar().expect("codifica"));
    }
    cliente.enviar_bruto(&lote);

    for (id, esperado) in [(10, b"1".as_slice()), (11, b"2"), (12, b"3")] {
        let resposta = cliente.receber();
        assert_eq!((resposta.opcode, resposta.id), (opcode::VALOR, id));
        assert_eq!(
            decodificar_valor(&resposta.payload).expect("valor"),
            esperado
        );
    }

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn half_close_ainda_recebe_resposta_pendente() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();
    cliente.enviar(&Quadro::novo(
        1,
        opcode::PUT,
        2,
        codificar_put(b"k", b"valor").expect("put"),
    ));
    assert_eq!(cliente.receber().opcode, opcode::OK);

    cliente.enviar(&Quadro::novo(
        1,
        opcode::GET,
        3,
        codificar_chave(b"k").expect("chave"),
    ));
    cliente
        .stream
        .shutdown(std::net::Shutdown::Write)
        .expect("half-close");
    let resposta = cliente.receber();
    assert_eq!((resposta.opcode, resposta.id), (opcode::VALOR, 3));
    assert_eq!(
        decodificar_valor(&resposta.payload).expect("valor"),
        b"valor"
    );
    assert!(cliente.eof(), "servidor deveria fechar depois de drenar");

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn requisicao_antes_do_handshake_fecha_com_erro_1() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.enviar(&Quadro::novo(
        1,
        opcode::GET,
        1,
        codificar_chave(b"k").expect("chave"),
    ));
    assert_eq!(cliente.codigo_de_erro(), codigo_erro::HANDSHAKE_OBRIGATORIO);
    assert!(cliente.eof());

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn versao_sem_intersecao_fecha_com_erro_2() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.enviar(&Quadro::novo(0, opcode::HELLO, 1, codificar_hello(9, 9)));
    assert_eq!(cliente.codigo_de_erro(), codigo_erro::VERSAO_NAO_SUPORTADA);
    assert!(cliente.eof());

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn opcode_desconhecido_responde_erro_sem_fechar() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();
    cliente.enviar(&Quadro::novo(1, 0x7F, 2, Vec::new()));
    assert_eq!(cliente.codigo_de_erro(), codigo_erro::OPCODE_DESCONHECIDO);

    cliente.enviar(&Quadro::novo(
        1,
        opcode::PUT,
        3,
        codificar_put(b"k", b"v").expect("put"),
    ));
    let resposta = cliente.receber();
    assert_eq!((resposta.opcode, resposta.id), (opcode::OK, 3));

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn quadro_grande_demais_falha_so_com_o_cabecalho() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();
    let mut cabecalho = Vec::new();
    cabecalho.extend_from_slice(&MAGIC);
    cabecalho.push(1);
    cabecalho.push(opcode::PUT);
    cabecalho.extend_from_slice(&0u16.to_be_bytes());
    cabecalho.extend_from_slice(&77u32.to_be_bytes());
    cabecalho.extend_from_slice(&(MAX_QUADRO as u32).to_be_bytes());
    cliente.enviar_bruto(&cabecalho);
    let resposta = cliente.receber();
    assert_eq!(resposta.opcode, opcode::ERRO);
    let (codigo, _) = decodificar_erro(&resposta.payload).expect("erro");
    assert_eq!(codigo, codigo_erro::QUADRO_GRANDE);
    assert!(cliente.eof());

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn truncamento_no_meio_do_quadro_responde_erro() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = Cliente::conectar(&endereco);
    cliente.handshake();
    let quadro = Quadro::novo(
        1,
        opcode::PUT,
        2,
        codificar_put(b"chave", b"valor").expect("put"),
    );
    let bytes = quadro.codificar().expect("codifica");
    cliente.enviar_bruto(&bytes[..10]);
    cliente
        .stream
        .shutdown(std::net::Shutdown::Write)
        .expect("half-close");
    let resposta = cliente.receber();
    assert_eq!(resposta.opcode, opcode::ERRO);
    let (codigo, _) = decodificar_erro(&resposta.payload).expect("erro");
    assert_eq!(codigo, codigo_erro::PAYLOAD_INVALIDO);

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn conexao_ociosa_fecha_apos_timeout() {
    let (endereco, sinal, servidor) = iniciar(Duration::from_millis(40));
    let mut cliente = Cliente::conectar(&endereco);
    let inicio = std::time::Instant::now();
    assert!(cliente.eof(), "servidor deveria fechar a conexão ociosa");
    assert!(inicio.elapsed() >= Duration::from_millis(30));

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}
