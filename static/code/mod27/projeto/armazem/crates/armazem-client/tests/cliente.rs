//! Testes de ponta a ponta do cliente contra o servidor binário real.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use armazem_client::{Cliente, ErroCliente};
use armazem_runtime::sinal::Sinal;
use armazem_server::{Config, executar_com_sinal};

fn iniciar() -> (String, Sinal, thread::JoinHandle<()>) {
    let (envia_endereco, recebe_endereco) = mpsc::channel();
    let sinal = Sinal::novo();
    let sinal_servidor = sinal.clone();
    let servidor = thread::spawn(move || {
        let config = Config {
            endereco: "127.0.0.1:0".to_owned(),
            shards: 2,
            timeout: Duration::from_secs(5),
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
fn cliente_faz_handshake_e_opera() {
    let (endereco, sinal, servidor) = iniciar();
    let mut cliente = Cliente::conectar(endereco.as_str()).expect("conecta");
    assert_eq!(cliente.handshake(1, 1).expect("handshake"), 1);
    assert_eq!(cliente.versao(), Some(1));

    for (chave, valor) in [("a", "1"), ("b", "2"), ("c", "3"), ("d", "4"), ("e", "5")] {
        cliente
            .inserir(chave.as_bytes(), valor.as_bytes())
            .expect("insere");
    }
    assert_eq!(cliente.obter(b"c").expect("obtem"), Some(b"3".to_vec()));
    assert_eq!(cliente.obter(b"ausente").expect("obtem"), None);

    let itens = cliente.scan_tudo(2).expect("scan");
    let chaves: Vec<String> = itens
        .iter()
        .map(|(chave, _)| String::from_utf8(chave.clone()).expect("utf8"))
        .collect();
    assert_eq!(chaves, ["a", "b", "c", "d", "e"]);

    assert!(cliente.remover(b"b").expect("remove"));
    assert!(!cliente.remover(b"b").expect("remove ausente"));
    assert_eq!(cliente.obter(b"b").expect("obtem"), None);

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}

#[test]
fn cliente_recebe_erro_de_versao_no_handshake() {
    let (endereco, sinal, servidor) = iniciar();
    let mut cliente = Cliente::conectar(endereco.as_str()).expect("conecta");
    match cliente.handshake(9, 9) {
        Err(ErroCliente::Servidor { codigo, .. }) => assert_eq!(codigo, 2),
        outro => panic!("esperava erro de versão, veio {outro:?}"),
    }

    sinal.disparar();
    servidor.join().expect("thread sem panic");
}
