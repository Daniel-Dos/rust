// TODO: implemente o servidor TCP mínimo do armazém (uma conexão por vez).
//
// Tarefas:
// 1. Valide a Config e implemente o mesmo protocolo textual do Módulo 02
//    (inserir, obter, remover, listar, saude, encerrar), linha por linha.
// 2. `executar_com` cria `Executor`, `ArmazemSharded`, `TcpListener`, chama o
//    callback com o endereço e roda `block_on`.
// 3. Aceite uma conexão, leia bytes até `\n`, acumule linhas parciais e
//    responda cada linha completa.
// 4. Trate EOF, `encerrar` e erro de I/O encerrando a conexão; o servidor de
//    uma conexão termina quando ela fecha.
// 5. O timeout, o atendimento concorrente e o shutdown chegam no passo 4.

use std::net::SocketAddr;
use std::time::Duration;

use armazem_core::MetricasSnapshot;

pub struct Config {
    pub endereco: String,
    pub shards: usize,
    pub timeout: Duration,
}

pub fn executar_com<F>(
    _config: Config,
    _ao_vincular: F,
) -> Result<MetricasSnapshot, crate::ErroServidor>
where
    F: FnOnce(SocketAddr),
{
    todo!("montar runtime, store e listener e servir uma conexão")
}
