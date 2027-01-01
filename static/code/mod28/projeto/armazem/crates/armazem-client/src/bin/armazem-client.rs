//! Binário do cliente binário do `armazem`.
//!
//! Uso:
//! `armazem-client --endereco 127.0.0.1:7878 put chave valor`
//! `armazem-client --endereco 127.0.0.1:7878 get chave`
//! `armazem-client --endereco 127.0.0.1:7878 delete chave`
//! `armazem-client --endereco 127.0.0.1:7878 scan [--limite N] [--cursor N]`

use std::io::Write as _;
use std::process::ExitCode;

use armazem_client::{Cliente, ErroCliente};

const USO: &str = "uso: armazem-client --endereco ADDR put CHAVE VALOR | import CHAVE VALOR | get CHAVE | delete CHAVE | scan [--limite N] [--cursor N] | health | ready | metrics | caos-iniciar | caos-parar | flags trace TRACEPARENT";

fn executar() -> Result<ExitCode, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut endereco: Option<String> = None;
    let mut trace: Option<String> = None;
    if let Some(posicao) = args.iter().position(|arg| arg == "--trace") {
        if posicao + 1 >= args.len() {
            return Err(format!("valor ausente para --trace\n{USO}"));
        }
        trace = Some(args.remove(posicao + 1));
        args.remove(posicao);
    }
    if let Some(posicao) = args.iter().position(|arg| arg == "--endereco") {
        if posicao + 1 >= args.len() {
            return Err(format!("valor ausente para --endereco\n{USO}"));
        }
        let valor = args.remove(posicao + 1);
        args.remove(posicao);
        endereco = Some(valor);
    }
    let Some(endereco) = endereco else {
        return Err(format!("--endereco é obrigatório\n{USO}"));
    };
    if args.is_empty() {
        return Err(USO.to_owned());
    }

    let mut cliente = Cliente::conectar(endereco.as_str()).map_err(|erro| erro.to_string())?;
    cliente
        .handshake(1, 2)
        .map_err(|erro| format!("handshake falhou: {erro}"))?;
    if let Some(trace) = trace.as_deref() {
        cliente.definir_traceparent(Some(trace));
    }

    match args[0].as_str() {
        "put" if args.len() == 3 => {
            cliente
                .inserir(args[1].as_bytes(), args[2].as_bytes())
                .map_err(|erro| erro.to_string())?;
            println!("ok");
        }
        "import" if args.len() == 3 => {
            cliente
                .importar(args[1].as_bytes(), args[2].as_bytes())
                .map_err(|erro| erro.to_string())?;
            println!("ok");
        }
        "health" if args.len() == 1 => {
            println!("{}", cliente.health().map_err(|erro| erro.to_string())?);
        }
        "ready" if args.len() == 1 => {
            println!("{}", cliente.ready().map_err(|erro| erro.to_string())?);
        }
        "metrics" if args.len() == 1 => {
            print!("{}", cliente.metrics().map_err(|erro| erro.to_string())?);
        }
        "caos-iniciar" if args.len() == 1 => {
            println!(
                "{}",
                cliente.iniciar_caos().map_err(|erro| erro.to_string())?
            );
        }
        "caos-parar" if args.len() == 1 => {
            println!("{}", cliente.parar_caos().map_err(|erro| erro.to_string())?);
        }
        "get" if args.len() == 2 => match cliente.obter(args[1].as_bytes()) {
            Ok(Some(valor)) => {
                let mut saida = std::io::stdout().lock();
                saida
                    .write_all(&valor)
                    .and_then(|()| saida.write_all(b"\n"))
                    .map_err(|erro| erro.to_string())?;
            }
            Ok(None) => {
                eprintln!("nao encontrado");
                return Ok(ExitCode::from(1));
            }
            Err(erro) => return Err(erro.to_string()),
        },
        "delete" if args.len() == 2 => {
            if cliente
                .remover(args[1].as_bytes())
                .map_err(|erro| erro.to_string())?
            {
                println!("ok");
            } else {
                println!("nao encontrado");
                return Ok(ExitCode::from(1));
            }
        }
        "scan" => {
            let mut limite: u16 = 64;
            let mut cursor: u32 = 0;
            let mut indice = 1;
            while indice < args.len() {
                match args[indice].as_str() {
                    "--limite" => {
                        let valor = args
                            .get(indice + 1)
                            .ok_or_else(|| format!("valor ausente para --limite\n{USO}"))?;
                        limite = valor
                            .parse()
                            .map_err(|_| format!("limite inválido: {valor:?}"))?;
                        if !(1..=64).contains(&limite) {
                            return Err("limite deve estar entre 1 e 64".to_owned());
                        }
                        indice += 2;
                    }
                    "--cursor" => {
                        let valor = args
                            .get(indice + 1)
                            .ok_or_else(|| format!("valor ausente para --cursor\n{USO}"))?;
                        cursor = valor
                            .parse()
                            .map_err(|_| format!("cursor inválido: {valor:?}"))?;
                        indice += 2;
                    }
                    outro => return Err(format!("argumento desconhecido: {outro}\n{USO}")),
                }
            }
            let (proximo, itens) = cliente
                .scan(cursor, limite)
                .map_err(|erro| erro.to_string())?;
            for (chave, valor) in itens {
                println!(
                    "{}={}",
                    String::from_utf8_lossy(&chave),
                    String::from_utf8_lossy(&valor)
                );
            }
            println!("proximo={proximo}");
        }
        _ => return Err(USO.to_owned()),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match executar() {
        Ok(codigo) => codigo,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::from(2)
        }
    }
}
