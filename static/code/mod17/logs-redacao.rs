use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use secrecy::SecretBox;
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Buffer {
    fn conteudo(&self) -> String {
        String::from_utf8(self.0.lock().expect("buffer").clone()).expect("utf8")
    }
}

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("buffer").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Buffer {
    type Writer = Buffer;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Credencial {
    usuario: String,
    senha: SecretBox<String>,
    token: SecretBox<String>,
}

/// `skip` tira senha e token dos campos do span; só o usuário é registrado.
#[tracing::instrument(skip(senha, token))]
fn autenticar(usuario: &str, senha: &str, token: &str) -> bool {
    let senha_correta = senha == "senha-da-maria";
    if senha_correta && !token.is_empty() {
        tracing::info!("login autorizado");
        true
    } else {
        tracing::warn!(motivo = "credencial invalida", "login recusado");
        false
    }
}

fn registrar_auditoria(ator: &str, acao: &str, recurso: &str, resultado: &str) {
    tracing::info!(
        ator,
        acao,
        recurso,
        resultado,
        "auditoria"
    );
}

fn main() {
    let credencial = Credencial {
        usuario: "maria".to_owned(),
        senha: SecretBox::new(Box::new("senha-da-maria".to_owned())),
        token: SecretBox::new(Box::new("tok-abc-123".to_owned())),
    };
    let debug = format!("{credencial:?}");
    println!("debug redigido: {}", !debug.contains("senha-da-maria") && !debug.contains("tok-abc-123"));

    let buffer = Buffer::default();
    let assinante = tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_writer(buffer.clone())
        .finish();

    tracing::subscriber::with_default(assinante, || {
        autenticar("maria", "senha-errada", "tok-abc-123");
        autenticar("maria", "senha-da-maria", "tok-abc-123");
        registrar_auditoria("maria", "produto.criado", "SKU-100", "sucesso");
    });

    let saida = buffer.conteudo();
    println!("{}", saida.trim());
    println!("log contem senha: {}", saida.contains("senha-da-maria") || saida.contains("senha-errada"));
    println!("log contem token: {}", saida.contains("tok-abc-123"));
}
