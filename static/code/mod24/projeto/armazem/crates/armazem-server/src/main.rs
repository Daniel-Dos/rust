//! Binário do servidor TCP do `armazem` com protocolo binário versionado.
//!
//! O protocolo (cabeçalho, opcodes e payloads) fica em `armazem-proto`; esta
//! crate cuida de handshake, sessão, fila limitada, timeout e shutdown.

use std::process::ExitCode;

use armazem_server::{Config, executar_com};

fn executar_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = match Config::parse(&args) {
        Ok(config) => config,
        Err(erro) => {
            println!("erro de configuração: {erro}");
            return ExitCode::from(2);
        }
    };

    let shards = config.shards;
    let timeout_ms = config.timeout.as_millis();
    let resultado = executar_com(config, move |endereco| {
        println!("escutando={endereco} shards={shards} timeout_ms={timeout_ms}");
    });

    match resultado {
        Ok(metricas) => {
            println!(
                "shutdown: insercoes={} leituras={} remocoes={} erros={} importados={}",
                metricas.insercoes,
                metricas.leituras,
                metricas.remocoes,
                metricas.erros,
                metricas.importados
            );
            ExitCode::SUCCESS
        }
        Err(erro) => {
            println!("erro: {erro}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    executar_cli()
}
