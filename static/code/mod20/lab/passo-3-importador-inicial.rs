// TODO: implemente o ator de importação na nova crate `armazem-import`.
//
// Tarefas:
// 1. Valide a capacidade da fila em `1..=MAX_CAPACIDADE`.
// 2. Crie um `sync_channel(capacidade)` e mova o `Receiver` para a thread.
// 3. O worker consome `Mensagem`, chama `armazem.inserir` e responde no canal
//    de confirmação; em sucesso, chama `metricas.registrar_importado()`.
// 4. `importar` usa `send` (bloqueia com fila cheia) e espera a confirmação.
// 5. `tentar_importar` usa `try_send` e devolve `ErroArmazem::Sobrecarga`
//    quando a fila está cheia, sem bloquear.
// 6. `encerrar` fecha o canal e faz `join` no worker, drenando a fila.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender};
use std::thread::JoinHandle;

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, Resultado, Valor};

pub const CAPACIDADE_MIN: usize = 1;
pub const MAX_CAPACIDADE: usize = 1024;

struct Mensagem {
    chave: Chave,
    valor: Valor,
    resposta: SyncSender<Resultado<()>>,
}

pub struct Confirmacao;

impl Confirmacao {
    pub fn aguardar(self) -> Resultado<()> {
        todo!("receber o resultado enviado pelo worker")
    }
}

pub struct Importador {
    tx: Option<SyncSender<Mensagem>>,
    worker: Option<JoinHandle<()>>,
}

impl Importador {
    pub fn novo(
        _armazem: Arc<dyn Armazem>,
        _capacidade: usize,
        _metricas: Metricas,
    ) -> Resultado<Self> {
        todo!("validar capacidade, abrir sync_channel e iniciar a thread do ator")
    }

    pub fn importar(&self, _chave: Chave, _valor: Valor) -> Resultado<()> {
        todo!("enfileirar bloqueando e aguardar a confirmação")
    }

    pub fn tentar_importar(&self, _chave: Chave, _valor: Valor) -> Resultado<Confirmacao> {
        todo!("usar try_send e mapear Full para ErroArmazem::Sobrecarga")
    }

    pub fn encerrar(&mut self) -> Resultado<()> {
        todo!("fechar o canal e fazer join no worker")
    }
}

fn executar(_rx: Receiver<Mensagem>, _armazem: Arc<dyn Armazem>, _metricas: Metricas) {
    todo!("processar uma mensagem por vez e responder")
}
