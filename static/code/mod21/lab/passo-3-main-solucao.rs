//! Binário do servidor TCP mínimo do `armazem`.
//!
//! O protocolo textual é temporário e será substituído pelo protocolo binário
//! versionado no Módulo 04. O comando `encerrar` dispara o shutdown gracioso.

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
