//! Teste de ponta a ponta da persistência: o servidor grava no WAL, para e
//! sobe de novo no mesmo diretório preservando os dados confirmados.

use std::fs;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use armazem_client::Cliente;
use armazem_persist::Fsync;
use armazem_runtime::sinal::Sinal;
use armazem_server::{Config, executar_com_sinal};

fn iniciar(dir: String) -> (String, Sinal, thread::JoinHandle<()>) {
    let (envia_endereco, recebe_endereco) = mpsc::channel();
    let sinal = Sinal::novo();
    let sinal_servidor = sinal.clone();
    let servidor = thread::spawn(move || {
        let config = Config {
            endereco: "127.0.0.1:0".to_owned(),
            shards: 2,
            timeout: Duration::from_secs(5),
            data_dir: Some(dir),
            fsync: Fsync::Sempre,
            usar_mmap: false,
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
fn servidor_reinicia_com_dados_do_wal() {
    let dir = std::env::temp_dir().join(format!("armazem-server-persist-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let caminho = dir.to_string_lossy().to_string();

    {
        let (endereco, sinal, servidor) = iniciar(caminho.clone());
        let mut cliente = Cliente::conectar(endereco.as_str()).expect("conecta");
        assert_eq!(cliente.handshake(1, 1).expect("handshake"), 1);
        cliente.inserir(b"sku-1", b"abc").expect("put");
        cliente.inserir(b"sku-2", b"def").expect("put");
        cliente.remover(b"sku-1").expect("delete");
        sinal.disparar();
        servidor.join().expect("servidor encerrou");
    }

    {
        let (endereco, sinal, servidor) = iniciar(caminho.clone());
        let mut cliente = Cliente::conectar(endereco.as_str()).expect("conecta");
        assert_eq!(cliente.handshake(1, 1).expect("handshake"), 1);
        assert_eq!(cliente.obter(b"sku-1").expect("get"), None);
        assert_eq!(
            cliente.obter(b"sku-2").expect("get"),
            Some(b"def".to_vec())
        );
        cliente.inserir(b"sku-3", b"ghi").expect("put");
        sinal.disparar();
        servidor.join().expect("servidor encerrou");
    }

    let relatorio = armazem_persist::Persistente::verificar(&dir).expect("verificar");
    assert_eq!(relatorio.ultimo_lsn.get(), 4);
    assert!(relatorio.registros >= 4);
    let _ = fs::remove_dir_all(&dir);
}
