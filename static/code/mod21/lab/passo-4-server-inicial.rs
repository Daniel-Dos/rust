// TODO: evolua o servidor de uma conexão para conexões concorrentes com
// timeout, cancelamento e shutdown gracioso.
//
// Tarefas:
// 1. Crie um `Sinal` de shutdown e um `Spawner`; o laço raiz corre entre
//    `listener.aceitar()` e `shutdown.esperar()` com `Reactor::selecionar`.
// 2. Cada conexão aceita vira uma tarefa com `spawner.spawn`.
// 3. Em `atender_conexao`, envolva `stream.ler` e cada escrita com
//    `reator.timeout(config.timeout, ...)` e trate `TempoEsgotado` respondendo
//    `erro: timeout\n` antes de fechar.
// 4. Corra leitura e `shutdown.esperar()` para que uma conexão ociosa seja
//    cancelada quando outra conexão enviar `encerrar`.
// 5. Ao receber `encerrar`, escreva `ok: encerrando\n` e só então dispare o
//    sinal de shutdown.

use std::net::SocketAddr;

use armazem_core::MetricasSnapshot;

pub fn executar_com<F>(
    _config: crate::Config,
    _ao_vincular: F,
) -> Result<MetricasSnapshot, crate::ErroServidor>
where
    F: FnOnce(SocketAddr),
{
    todo!("conexões concorrentes, timeout, cancelamento e shutdown")
}
