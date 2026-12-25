//! Ator de importação com fila limitada, confirmação por item e dreno no
//! encerramento.
//!
//! A capacidade 2 é o limite da fila: `importar` bloquearia se a fila
//! estivesse cheia. Como cada chamada espera a confirmação, o `main` mantém o
//! ritmo do ator e vê o resultado de cada gravação.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

struct Estado {
    dados: Mutex<BTreeMap<String, Vec<u8>>>,
    importados: AtomicUsize,
}

struct Mensagem {
    chave: String,
    valor: Vec<u8>,
    resposta: SyncSender<usize>,
}

struct Importador {
    tx: SyncSender<Mensagem>,
    worker: Option<JoinHandle<()>>,
    estado: Arc<Estado>,
}

impl Importador {
    fn novo(capacidade: usize) -> Self {
        let estado = Arc::new(Estado {
            dados: Mutex::new(BTreeMap::new()),
            importados: AtomicUsize::new(0),
        });
        let (tx, rx) = mpsc::sync_channel(capacidade);
        let estado_worker = Arc::clone(&estado);
        let worker = thread::spawn(move || ator(rx, estado_worker));
        Self {
            tx,
            worker: Some(worker),
            estado,
        }
    }

    fn importar(&self, chave: &str, valor: &str) -> usize {
        let (resposta, confirmacao) = mpsc::sync_channel(1);
        self.tx
            .send(Mensagem {
                chave: chave.to_owned(),
                valor: valor.as_bytes().to_vec(),
                resposta,
            })
            .expect("fila aberta");
        confirmacao.recv().expect("ator confirmou")
    }

    fn encerrar(mut self) {
        drop(self.tx);
        if let Some(worker) = self.worker.take() {
            worker.join().expect("ator sem panic");
        }
    }
}

fn ator(rx: Receiver<Mensagem>, estado: Arc<Estado>) {
    while let Ok(mensagem) = rx.recv() {
        let tamanho = mensagem.valor.len();
        estado
            .dados
            .lock()
            .expect("estado sem envenenamento")
            .insert(mensagem.chave, mensagem.valor);
        estado.importados.fetch_add(1, Ordering::Relaxed);
        let _ = mensagem.resposta.send(tamanho);
    }
}

fn main() {
    let importador = Importador::novo(2);

    for (chave, valor) in [("sku-1", "abc"), ("sku-2", "defg"), ("sku-3", "xyz")] {
        let tamanho = importador.importar(chave, valor);
        println!("importado {chave}: {tamanho} bytes");
    }

    let estado = Arc::clone(&importador.estado);
    importador.encerrar();
    println!(
        "total={} importados={}",
        estado.dados.lock().expect("lock").len(),
        estado.importados.load(Ordering::Relaxed)
    );
}
