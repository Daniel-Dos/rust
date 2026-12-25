//! Ator de armazenamento: um dono dos dados, comandos moveis e respostas por
//! canal. O chamador nunca recebe um `MutexGuard`.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, JoinHandle};

#[derive(Debug)]
enum Comando {
    Inserir {
        chave: String,
        valor: Vec<u8>,
        resposta: SyncSender<Result<(), String>>,
    },
    Obter {
        chave: String,
        resposta: SyncSender<Option<Vec<u8>>>,
    },
    Encerrar {
        resposta: SyncSender<usize>,
    },
}

#[derive(Clone)]
struct Ator {
    comandos: SyncSender<Comando>,
}

#[derive(Debug)]
enum ErroAtor {
    Desconectado,
    RespostaPerdida,
    Recusado(String),
}

impl Ator {
    fn iniciar() -> (Self, JoinHandle<()>) {
        let (tx, rx) = mpsc::sync_channel::<Comando>(4);
        let thread = thread::spawn(move || {
            let mut dados = BTreeMap::<String, Vec<u8>>::new();
            while let Ok(comando) = rx.recv() {
                match comando {
                    Comando::Inserir {
                        chave,
                        valor,
                        resposta,
                    } => {
                        dados.insert(chave, valor);
                        let _ = resposta.try_send(Ok(()));
                    }
                    Comando::Obter { chave, resposta } => {
                        let _ = resposta.try_send(dados.get(&chave).cloned());
                    }
                    Comando::Encerrar { resposta } => {
                        let _ = resposta.try_send(dados.len());
                        break;
                    }
                }
            }
        });
        (Self { comandos: tx }, thread)
    }

    fn inserir(&self, chave: String, valor: Vec<u8>) -> Result<(), ErroAtor> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.comandos
            .send(Comando::Inserir {
                chave,
                valor,
                resposta: tx,
            })
            .map_err(|_| ErroAtor::Desconectado)?;
        rx.recv()
            .map_err(|_| ErroAtor::RespostaPerdida)?
            .map_err(ErroAtor::Recusado)
    }

    fn obter(&self, chave: String) -> Result<Option<Vec<u8>>, ErroAtor> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.comandos
            .send(Comando::Obter {
                chave,
                resposta: tx,
            })
            .map_err(|_| ErroAtor::Desconectado)?;
        rx.recv().map_err(|_| ErroAtor::RespostaPerdida)
    }

    fn encerrar(self) -> Result<usize, ErroAtor> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.comandos
            .send(Comando::Encerrar { resposta: tx })
            .map_err(|_| ErroAtor::Desconectado)?;
        rx.recv().map_err(|_| ErroAtor::RespostaPerdida)
    }
}

fn main() {
    let (ator, thread) = Ator::iniciar();

    ator.inserir("sku-1".to_owned(), b"abc".to_vec())
        .expect("insercao aceita");
    ator.inserir("sku-2".to_owned(), b"defg".to_vec())
        .expect("insercao aceita");

    match ator.obter("sku-1".to_owned()) {
        Ok(Some(valor)) => println!("sku-1 = {}", String::from_utf8_lossy(&valor)),
        Ok(None) => println!("sku-1 ausente"),
        Err(erro) => println!("falha: {erro:?}"),
    }

    // O `self` e consumido: so um chamador encerra e libera o canal.
    let total = ator.encerrar().expect("ator encerra");
    thread.join().expect("thread do ator sem panic");
    println!("ator encerrado com {total} chaves");
}
