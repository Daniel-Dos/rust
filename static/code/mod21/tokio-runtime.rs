//! Anatomia de um runtime Tokio em um exemplo só: `current_thread`, I/O
//! driver, time driver e blocking pool.
//!
//! Dependências: `tokio = { version = "1", features = ["rt", "time", "net", "io-util"] }`
//! Rode com `cargo run`. O laboratório do `armazem` não depende do Tokio;
//! este snippet existe para comparar o runtime próprio com o do Tokio.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

fn main() -> io::Result<()> {
    // Equivale a `#[tokio::main(flavor = "current_thread")]`: um worker,
    // com I/O e tempo habilitados pelo `enable_all()`.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    runtime.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let endereco = listener.local_addr()?;

        // `spawn` entrega a task ao agendador do runtime.
        let cliente = tokio::spawn(async move {
            let mut stream = TcpStream::connect(endereco).await?;
            stream.write_all(b"ping").await?;
            let mut resposta = [0u8; 4];
            stream.read_exact(&mut resposta).await?;
            Ok::<_, io::Error>(resposta)
        });

        // Time driver: o `timeout` não usa thread própria.
        let (mut servidor, _) = tokio::time::timeout(
            Duration::from_millis(100),
            listener.accept(),
        )
        .await
        .expect("timeout no accept")?;

        let mut buffer = [0u8; 4];
        servidor.read_exact(&mut buffer).await?;
        servidor.write_all(&buffer).await?;

        // Blocking pool: trabalho síncrono sai do worker async.
        let soma = tokio::task::spawn_blocking(|| (1..=100).sum::<u32>())
            .await
            .expect("panic na blocking pool");

        let resposta = cliente.await.expect("task falhou")?;
        println!(
            "recebido={} soma={}",
            String::from_utf8_lossy(&resposta),
            soma
        );
        Ok(())
    })
}
