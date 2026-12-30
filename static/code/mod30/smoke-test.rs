//! Smoke test de pos-deploy: confere GET /health e sai com codigo 1 se falhar.
//!
//! Uso:
//!     cargo run --bin aula-smoke-test -- http://127.0.0.1:8080
//!
//! O exemplo usa so a biblioteca padrao e serve para quando o ambiente de
//! destino nao tem `curl`. Para HTTPS, use um cliente TLS como o `reqwest`.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

fn main() {
    let base = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "http://127.0.0.1:8080".to_owned());
    let sem_esquema = base.trim_start_matches("http://");
    let endereco = sem_esquema.split('/').next().unwrap_or(sem_esquema);

    let alvo = endereco
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
        .unwrap_or_else(|| panic!("endereco invalido: {endereco}"));

    let mut stream =
        TcpStream::connect_timeout(&alvo, Duration::from_secs(5)).expect("conectar no servico");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("configurar timeout de leitura");

    let requisicao =
        format!("GET /health HTTP/1.1\r\nHost: {endereco}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(requisicao.as_bytes())
        .expect("enviar requisicao");

    let mut resposta = String::new();
    stream
        .read_to_string(&mut resposta)
        .expect("ler resposta");
    let status = resposta.lines().next().unwrap_or_default();

    if status.contains(" 200 ") {
        println!("smoke ok: {status}");
    } else {
        eprintln!("smoke falhou: {status}");
        std::process::exit(1);
    }
}
