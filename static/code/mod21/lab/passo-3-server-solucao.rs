//! Servidor TCP mínimo da etapa 3: uma conexão por vez, sem timeout.
//!
//! O passo 4 troca o atendimento sequencial por tarefas concorrentes com
//! timeout, cancelamento e sinal de shutdown.

use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use armazem_core::{Armazem, Chave, ErroArmazem, MetricasSnapshot, Valor};
use armazem_runtime::executor::Executor;
use armazem_runtime::net::{TcpListener, TcpStream};
use armazem_store::{ArmazemSharded, MAX_SHARDS};

const LINHA_MAX_BYTES: usize = 8 * 1024;

#[derive(Debug)]
pub enum ErroServidor {
    Configuracao(String),
    Io(io::Error),
    Armazem(ErroArmazem),
}

impl fmt::Display for ErroServidor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuracao(detalhe) => write!(formatter, "configuração inválida: {detalhe}"),
            Self::Io(erro) => write!(formatter, "erro de I/O: {erro}"),
            Self::Armazem(erro) => write!(formatter, "erro do armazém: {erro}"),
        }
    }
}

impl std::error::Error for ErroServidor {}

impl From<io::Error> for ErroServidor {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<ErroArmazem> for ErroServidor {
    fn from(erro: ErroArmazem) -> Self {
        Self::Armazem(erro)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub endereco: String,
    pub shards: usize,
    pub timeout: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            endereco: "127.0.0.1:7878".to_owned(),
            shards: 8,
            timeout: Duration::from_millis(1_000),
        }
    }
}

impl Config {
    pub fn parse(args: &[String]) -> Result<Self, ErroServidor> {
        let mut config = Self::default();
        let mut indice = 0;
        while indice < args.len() {
            match args[indice].as_str() {
                "--endereco" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| ErroServidor::Configuracao("valor ausente para --endereco".to_owned()))?;
                    if valor.trim().is_empty() {
                        return Err(ErroServidor::Configuracao(
                            "--endereco não pode ser vazio".to_owned(),
                        ));
                    }
                    config.endereco = valor.clone();
                    indice += 2;
                }
                "--shards" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| ErroServidor::Configuracao("valor ausente para --shards".to_owned()))?;
                    let numero: usize = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!(
                            "shards inválido: {valor:?} (use um inteiro entre 1 e {MAX_SHARDS})"
                        ))
                    })?;
                    if !(1..=MAX_SHARDS).contains(&numero) {
                        return Err(ErroServidor::Configuracao(format!(
                            "shards deve estar entre 1 e {MAX_SHARDS} (recebido {numero})"
                        )));
                    }
                    config.shards = numero;
                    indice += 2;
                }
                "--timeout-ms" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| ErroServidor::Configuracao("valor ausente para --timeout-ms".to_owned()))?;
                    let milissegundos: u64 = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!(
                            "timeout-ms inválido: {valor:?} (use um inteiro entre 1 e 60000)"
                        ))
                    })?;
                    if !(1..=60_000).contains(&milissegundos) {
                        return Err(ErroServidor::Configuracao(format!(
                            "timeout-ms deve estar entre 1 e 60000 (recebido {milissegundos})"
                        )));
                    }
                    config.timeout = Duration::from_millis(milissegundos);
                    indice += 2;
                }
                desconhecido => {
                    return Err(ErroServidor::Configuracao(format!(
                        "argumento desconhecido: {desconhecido}"
                    )));
                }
            }
        }
        Ok(config)
    }
}

pub fn executar(config: Config) -> Result<MetricasSnapshot, ErroServidor> {
    executar_com(config, |_| {})
}

pub fn executar_com<F>(
    config: Config,
    ao_vincular: F,
) -> Result<MetricasSnapshot, ErroServidor>
where
    F: FnOnce(SocketAddr),
{
    let mut executor = Executor::novo()?;
    let reator = executor.reator();
    let store = ArmazemSharded::novo(config.shards)?;
    let metricas = store.metricas();
    let armazem: Arc<dyn Armazem> = Arc::new(store);
    let listener = TcpListener::vincular(&reator, config.endereco.as_str())?;
    ao_vincular(listener.endereco()?);

    let _timeout = config.timeout;
    executor.block_on(async move {
        let (stream, _endereco) = listener.aceitar().await?;
        atender_conexao(stream, armazem.as_ref()).await?;
        Ok::<(), ErroServidor>(())
    })?;
    Ok(metricas.snapshot())
}

async fn atender_conexao(mut stream: TcpStream, armazem: &dyn Armazem) -> io::Result<()> {
    let mut pendente: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 1024];

    loop {
        let lidos = stream.ler(&mut buffer).await?;
        if lidos == 0 {
            return Ok(());
        }
        pendente.extend_from_slice(&buffer[..lidos]);
        while let Some(posicao) = pendente.iter().position(|byte| *byte == b'\n') {
            let mut linha: Vec<u8> = pendente.drain(..=posicao).collect();
            linha.pop();
            let texto = String::from_utf8_lossy(&linha);
            let texto = texto.trim();
            if texto.is_empty() {
                continue;
            }
            let (resposta, encerrar) = processar_comando(texto, armazem);
            stream.escrever_tudo(resposta.as_bytes()).await?;
            if encerrar {
                return Ok(());
            }
        }
        if pendente.len() > LINHA_MAX_BYTES {
            stream
                .escrever_tudo(b"erro: linha muito longa\n")
                .await?;
            return Ok(());
        }
    }
}

fn responder(resultado: Result<String, ErroArmazem>) -> (String, bool) {
    (
        resultado.unwrap_or_else(|erro| format!("erro: {erro}\n")),
        false,
    )
}

fn processar_comando(linha: &str, armazem: &dyn Armazem) -> (String, bool) {
    let tokens: Vec<&str> = linha.split_whitespace().collect();
    match tokens.as_slice() {
        ["saude"] => ("ok: pronto=true\n".to_owned(), false),
        ["encerrar"] => ("ok: encerrando\n".to_owned(), true),
        ["inserir", chave, valor] => responder((|| -> Result<String, ErroArmazem> {
            let chave = Chave::nova(*chave)?;
            let bytes = valor.as_bytes().to_vec();
            let tamanho = bytes.len();
            armazem.inserir(chave.clone(), Valor::novo(bytes)?)?;
            Ok(format!("ok: inserido {chave} ({tamanho} bytes)\n"))
        })()),
        ["obter", chave] => responder((|| -> Result<String, ErroArmazem> {
            let chave = Chave::nova(*chave)?;
            let valor = armazem.obter(&chave)?;
            Ok(format!(
                "ok: {}={}\n",
                chave,
                String::from_utf8_lossy(valor.as_slice())
            ))
        })()),
        ["remover", chave] => responder((|| -> Result<String, ErroArmazem> {
            let chave = Chave::nova(*chave)?;
            let valor = armazem.remover(&chave)?;
            Ok(format!("ok: removido {chave} ({} bytes)\n", valor.len()))
        })()),
        ["listar"] => responder((|| -> Result<String, ErroArmazem> {
            let chaves = armazem.listar("")?;
            let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
            Ok(format!("ok: [{}]\n", nomes.join(", ")))
        })()),
        ["listar", prefixo] => responder((|| -> Result<String, ErroArmazem> {
            let chaves = armazem.listar(prefixo)?;
            let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
            Ok(format!("ok: [{}]\n", nomes.join(", ")))
        })()),
        _ => (
            "uso: inserir <chave> <valor> | obter <chave> | remover <chave> | listar [prefixo] | saude | encerrar\n"
                .to_owned(),
            false,
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn args(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn config_padrao_e_validacao() {
        assert_eq!(Config::parse(&[]).expect("padrão"), Config::default());
        let config = Config::parse(&args(&[
            "--endereco",
            "127.0.0.1:0",
            "--shards",
            "4",
            "--timeout-ms",
            "50",
        ]))
        .expect("válida");
        assert_eq!(config.endereco, "127.0.0.1:0");
        assert_eq!(config.shards, 4);
        assert_eq!(config.timeout, Duration::from_millis(50));

        assert!(Config::parse(&args(&["--shards", "0"])).is_err());
        assert!(Config::parse(&args(&["--timeout-ms", "0"])).is_err());
        assert!(Config::parse(&args(&["--desconhecido"])).is_err());
    }

    #[test]
    fn processar_comando_respeita_contrato_do_armazem() {
        let store = Arc::new(ArmazemSharded::novo(2).expect("store"));
        let armazem: Arc<dyn Armazem> = store;
        assert_eq!(
            processar_comando("inserir sku-1 abc", armazem.as_ref()),
            ("ok: inserido sku-1 (3 bytes)\n".to_owned(), false)
        );
        assert_eq!(
            processar_comando("obter sku-1", armazem.as_ref()),
            ("ok: sku-1=abc\n".to_owned(), false)
        );
        assert_eq!(
            processar_comando("listar sku-", armazem.as_ref()),
            ("ok: [sku-1]\n".to_owned(), false)
        );
        assert_eq!(
            processar_comando("obter ausente", armazem.as_ref()),
            ("erro: chave não encontrada: ausente\n".to_owned(), false)
        );
        assert_eq!(
            processar_comando("encerrar", armazem.as_ref()),
            ("ok: encerrando\n".to_owned(), true)
        );
    }
}
