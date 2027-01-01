//! Transporte localhost para mensagens de consenso.
//!
//! O exemplo sobe um servidor em 127.0.0.1:0, conecta um cliente na mesma
//! máquina e troca quadros com prefixo de tamanho em big-endian. No cluster
//! real, o payload seria decodificado como RequestVote ou AppendEntries e
//! entregue ao `ClusterRaft`; aqui o foco é o transporte e o enquadramento.
//!
//! Rode com:
//! `rustc --edition 2024 cluster_localhost.rs -o /tmp/cluster-localhost`
//! `/tmp/cluster-localhost`

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const MAX_QUADRO: usize = 1024;
const TIMEOUT: Duration = Duration::from_secs(2);

fn escrever_quadro(stream: &mut TcpStream, tipo: &str, corpo: &str) -> io::Result<()> {
    let mensagem = format!("{tipo}|{corpo}");
    if mensagem.len() > MAX_QUADRO {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "quadro acima do limite",
        ));
    }
    stream.write_all(&(mensagem.len() as u32).to_be_bytes())?;
    stream.write_all(mensagem.as_bytes())?;
    stream.flush()
}

fn ler_quadro(stream: &mut TcpStream) -> io::Result<String> {
    let mut tamanho = [0u8; 4];
    stream.read_exact(&mut tamanho)?;
    let tamanho = u32::from_be_bytes(tamanho) as usize;
    if tamanho > MAX_QUADRO {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "quadro acima do limite",
        ));
    }
    let mut bytes = vec![0u8; tamanho];
    stream.read_exact(&mut bytes)?;
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "payload nao e UTF-8"))
}

fn servir(listener: TcpListener) -> io::Result<usize> {
    let (mut stream, _endereco) = listener.accept()?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;

    let primeira = ler_quadro(&mut stream)?;
    let segunda = ler_quadro(&mut stream)?;
    println!("servidor recebeu: {primeira}");
    println!("servidor recebeu: {segunda}");

    escrever_quadro(&mut stream, "VoteReply", "termo=2;concedido=true")?;
    escrever_quadro(&mut stream, "AppendReply", "termo=2;ok=true")?;
    Ok(2)
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let endereco = listener.local_addr()?;
    let servidor = thread::spawn(move || servir(listener));

    let mut cliente = TcpStream::connect(endereco)?;
    cliente.set_read_timeout(Some(TIMEOUT))?;
    cliente.set_write_timeout(Some(TIMEOUT))?;

    escrever_quadro(&mut cliente, "RequestVote", "termo=2;candidato=1;ultimo=1")?;
    escrever_quadro(
        &mut cliente,
        "AppendEntries",
        "termo=2;lider=1;prev=1;commit=1",
    )?;

    let resposta_voto = ler_quadro(&mut cliente)?;
    let resposta_append = ler_quadro(&mut cliente)?;
    let recebidos = servidor
        .join()
        .map_err(|_| io::Error::other("thread do servidor entrou em panic"))??;

    println!("cliente recebeu: {resposta_voto}");
    println!("cliente recebeu: {resposta_append}");
    println!(
        "loopback_ok=true quadros_cliente=2 quadros_servidor={recebidos} timeout_ms={}",
        TIMEOUT.as_millis()
    );
    Ok(())
}
