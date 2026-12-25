//! Testes de integração TCP do servidor: comandos, encerramento, timeout e
//! cancelamento de conexão ociosa.

use std::io::{BufRead, BufReader, Write as _};
use std::net::TcpStream as StdTcpStream;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use armazem_server::{Config, executar_com};

fn iniciar(timeout: Duration) -> (String, thread::JoinHandle<()>) {
    let (envia_endereco, recebe_endereco) = mpsc::channel();
    let servidor = thread::spawn(move || {
        let config = Config {
            endereco: "127.0.0.1:0".to_owned(),
            shards: 2,
            timeout,
        };
        executar_com(config, move |endereco| {
            envia_endereco
                .send(endereco.to_string())
                .expect("envia endereço");
        })
        .expect("servidor");
    });
    let endereco = recebe_endereco
        .recv_timeout(Duration::from_secs(2))
        .expect("servidor vinculou");
    (endereco, servidor)
}

#[test]
fn servidor_atende_comandos_e_encerra() {
    let (endereco, servidor) = iniciar(Duration::from_millis(1_000));
    let mut cliente = StdTcpStream::connect(&endereco).expect("conecta");
    cliente
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout leitura");
    cliente
        .write_all(b"inserir sku-1 abc\nobter sku-1\nlistar\nencerrar\n")
        .expect("envia comandos");
    let mut leitor = BufReader::new(cliente);
    let mut linhas = Vec::new();
    for _ in 0..4 {
        let mut linha = String::new();
        leitor.read_line(&mut linha).expect("lê resposta");
        linhas.push(linha.trim().to_owned());
    }
    assert_eq!(linhas[0], "ok: inserido sku-1 (3 bytes)");
    assert_eq!(linhas[1], "ok: sku-1=abc");
    assert_eq!(linhas[2], "ok: [sku-1]");
    assert_eq!(linhas[3], "ok: encerrando");
    servidor.join().expect("thread sem panic");
}

#[test]
fn timeout_responde_e_fecha_conexao() {
    let (endereco, servidor) = iniciar(Duration::from_millis(40));
    let mut ocioso = StdTcpStream::connect(&endereco).expect("conecta ocioso");
    ocioso
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout leitura");
    let mut leitor = BufReader::new(ocioso);
    let mut linha = String::new();
    leitor.read_line(&mut linha).expect("lê timeout");
    assert_eq!(linha.trim(), "erro: timeout");

    let mut cliente = StdTcpStream::connect(&endereco).expect("conecta encerrar");
    cliente
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout leitura");
    cliente.write_all(b"encerrar\n").expect("envia encerrar");
    let mut leitor = BufReader::new(cliente);
    linha.clear();
    leitor.read_line(&mut linha).expect("lê encerrando");
    assert_eq!(linha.trim(), "ok: encerrando");
    servidor.join().expect("thread sem panic");
}

#[test]
fn encerrar_cancela_conexao_ociosa() {
    let (endereco, servidor) = iniciar(Duration::from_secs(60));
    let mut ocioso = StdTcpStream::connect(&endereco).expect("conecta ocioso");
    ocioso
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout leitura");
    ocioso.write_all(b"saude\n").expect("envia saude");
    let mut leitor_ocioso = BufReader::new(ocioso);
    let mut linha = String::new();
    leitor_ocioso.read_line(&mut linha).expect("lê saúde");
    assert_eq!(linha.trim(), "ok: pronto=true");

    let mut admin = StdTcpStream::connect(&endereco).expect("conecta admin");
    admin
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout leitura");
    admin.write_all(b"encerrar\n").expect("envia encerrar");
    let mut leitor_admin = BufReader::new(admin);
    linha.clear();
    leitor_admin.read_line(&mut linha).expect("lê encerrando");
    assert_eq!(linha.trim(), "ok: encerrando");

    linha.clear();
    let resultado = leitor_ocioso.read_line(&mut linha);
    assert!(
        matches!(resultado, Ok(0) | Err(_)),
        "a conexão ociosa deveria fechar, veio {resultado:?}"
    );
    servidor.join().expect("thread sem panic");
}
