//! Ator de importação do `armazem`.
//!
//! O ator é dono do `Receiver` e processa uma mensagem por vez. A fila é
//! limitada: `importar` bloqueia quando ela está cheia (backpressure) e
//! `tentar_importar` devolve [`ErroArmazem::Sobrecarga`] sem bloquear.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, Resultado, Valor};

/// Capacidade mínima da fila de importação.
pub const CAPACIDADE_MIN: usize = 1;
/// Capacidade máxima da fila de importação.
pub const MAX_CAPACIDADE: usize = 1024;

struct Mensagem {
    chave: Chave,
    valor: Valor,
    resposta: SyncSender<Resultado<()>>,
}

/// Confirmação de um item enfileirado sem bloqueio.
pub struct Confirmacao {
    resposta: Receiver<Resultado<()>>,
}

impl Confirmacao {
    /// Espera o ator concluir o item e devolve o resultado.
    ///
    /// # Errors
    ///
    /// Propaga o erro do armazém ou retorna [`ErroArmazem::FalhaInterna`] se o
    /// ator encerrou antes de responder.
    pub fn aguardar(self) -> Resultado<()> {
        self.resposta.recv().map_err(|_| {
            ErroArmazem::FalhaInterna("importador encerrou antes de confirmar".to_owned())
        })?
    }
}

/// Handle do ator de importação.
pub struct Importador {
    tx: Option<SyncSender<Mensagem>>,
    worker: Option<JoinHandle<()>>,
}

impl Importador {
    /// Inicia o ator com uma fila de capacidade `capacidade`.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroArmazem::Configuracao`] quando `capacidade` está fora de
    /// `1..=MAX_CAPACIDADE`, ou [`ErroArmazem::FalhaInterna`] se a thread não
    /// puder ser criada.
    pub fn novo(
        armazem: Arc<dyn Armazem>,
        capacidade: usize,
        metricas: Metricas,
    ) -> Resultado<Self> {
        if !(CAPACIDADE_MIN..=MAX_CAPACIDADE).contains(&capacidade) {
            return Err(ErroArmazem::Configuracao(format!(
                "capacidade da fila deve estar entre {CAPACIDADE_MIN} e {MAX_CAPACIDADE} (recebido {capacidade})"
            )));
        }

        let (tx, rx) = mpsc::sync_channel(capacidade);
        let worker = thread::Builder::new()
            .name("armazem-importador".to_owned())
            .spawn(move || executar(rx, armazem, metricas))
            .map_err(|erro| {
                ErroArmazem::FalhaInterna(format!("falha ao iniciar importador: {erro}"))
            })?;

        Ok(Self {
            tx: Some(tx),
            worker: Some(worker),
        })
    }

    /// Enfileira o item, bloqueia se a fila estiver cheia e aguarda o ator
    /// confirmar a gravação.
    ///
    /// # Errors
    ///
    /// Propaga o erro do armazém; também retorna [`ErroArmazem::FalhaInterna`]
    /// se o importador já tiver sido encerrado.
    pub fn importar(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.enfileirar_bloqueante(chave, valor)?.aguardar()
    }

    /// Tenta enfileirar sem bloquear.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroArmazem::Sobrecarga`] quando a fila está cheia e
    /// [`ErroArmazem::FalhaInterna`] quando o importador já foi encerrado.
    pub fn tentar_importar(&self, chave: Chave, valor: Valor) -> Resultado<Confirmacao> {
        let (resposta_tx, resposta_rx) = mpsc::sync_channel(1);
        let mensagem = Mensagem {
            chave,
            valor,
            resposta: resposta_tx,
        };
        let tx = self
            .tx
            .as_ref()
            .ok_or_else(|| ErroArmazem::FalhaInterna("importador encerrado".to_owned()))?;
        match tx.try_send(mensagem) {
            Ok(()) => Ok(Confirmacao {
                resposta: resposta_rx,
            }),
            Err(TrySendError::Full(_)) => Err(ErroArmazem::Sobrecarga),
            Err(TrySendError::Disconnected(_)) => {
                Err(ErroArmazem::FalhaInterna("importador encerrado".to_owned()))
            }
        }
    }

    fn enfileirar_bloqueante(&self, chave: Chave, valor: Valor) -> Resultado<Confirmacao> {
        let (resposta_tx, resposta_rx) = mpsc::sync_channel(1);
        let mensagem = Mensagem {
            chave,
            valor,
            resposta: resposta_tx,
        };
        let tx = self
            .tx
            .as_ref()
            .ok_or_else(|| ErroArmazem::FalhaInterna("importador encerrado".to_owned()))?;
        tx.send(mensagem)
            .map_err(|_| ErroArmazem::FalhaInterna("importador encerrado".to_owned()))?;
        Ok(Confirmacao {
            resposta: resposta_rx,
        })
    }

    /// Fecha a fila, drena o que já foi enfileirado e espera o worker terminar.
    ///
    /// Chamar mais de uma vez é seguro: depois do primeiro encerramento, a
    /// operação devolve `Ok(())`.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroArmazem::FalhaInterna`] se o worker terminou em panic.
    pub fn encerrar(&mut self) -> Resultado<()> {
        drop(self.tx.take());
        let Some(worker) = self.worker.take() else {
            return Ok(());
        };
        match worker.join() {
            Ok(()) => Ok(()),
            Err(_) => Err(ErroArmazem::FalhaInterna(
                "worker do importador entrou em panic".to_owned(),
            )),
        }
    }
}

impl Drop for Importador {
    fn drop(&mut self) {
        let _ = self.encerrar();
    }
}

fn executar(rx: Receiver<Mensagem>, armazem: Arc<dyn Armazem>, metricas: Metricas) {
    while let Ok(mensagem) = rx.recv() {
        let resultado = armazem.inserir(mensagem.chave, mensagem.valor);
        if resultado.is_ok() {
            metricas.registrar_importado();
        }
        let _ = mensagem.resposta.send(resultado);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    fn chave(texto: &str) -> Chave {
        Chave::nova(texto).expect("chave de teste")
    }

    fn valor(texto: &str) -> Valor {
        Valor::novo(texto.as_bytes().to_vec()).expect("valor de teste")
    }

    struct ArmazemMemoria {
        dados: Mutex<BTreeMap<String, Vec<u8>>>,
    }

    impl ArmazemMemoria {
        fn novo() -> Self {
            Self {
                dados: Mutex::new(BTreeMap::new()),
            }
        }

        fn quantidade(&self) -> usize {
            self.dados.lock().expect("lock").len()
        }
    }

    impl Armazem for ArmazemMemoria {
        fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
            self.dados
                .lock()
                .expect("lock")
                .insert(chave.as_str().to_owned(), valor.into_bytes());
            Ok(())
        }

        fn obter(&self, chave: &Chave) -> Resultado<Valor> {
            let bytes = self
                .dados
                .lock()
                .expect("lock")
                .get(chave.as_str())
                .cloned()
                .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))?;
            Ok(Valor::novo(bytes)?)
        }

        fn remover(&self, chave: &Chave) -> Resultado<Valor> {
            let bytes = self
                .dados
                .lock()
                .expect("lock")
                .remove(chave.as_str())
                .ok_or_else(|| ErroArmazem::NaoEncontrado(chave.clone()))?;
            Ok(Valor::novo(bytes)?)
        }

        fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
            self.dados
                .lock()
                .expect("lock")
                .keys()
                .filter(|nome| nome.starts_with(prefixo))
                .cloned()
                .map(Chave::nova)
                .collect::<Result<Vec<_>, _>>()
                .map_err(ErroArmazem::from)
        }
    }

    #[test]
    fn rejeita_capacidade_invalida() {
        let armazem: Arc<dyn Armazem> = Arc::new(ArmazemMemoria::novo());
        let metricas = Metricas::nova();
        assert!(matches!(
            Importador::novo(Arc::clone(&armazem), 0, metricas.clone()),
            Err(ErroArmazem::Configuracao(_))
        ));
        assert!(matches!(
            Importador::novo(Arc::clone(&armazem), MAX_CAPACIDADE + 1, metricas),
            Err(ErroArmazem::Configuracao(_))
        ));
    }

    #[test]
    fn importa_e_conta_importados() {
        let store = Arc::new(ArmazemMemoria::novo());
        let armazem: Arc<dyn Armazem> = store.clone();
        let metricas = Metricas::nova();
        let mut importador =
            Importador::novo(armazem, 2, metricas.clone()).expect("importador");

        importador
            .importar(chave("sku-1"), valor("abc"))
            .expect("importar 1");
        importador
            .importar(chave("sku-2"), valor("def"))
            .expect("importar 2");
        importador.encerrar().expect("encerrar");

        assert_eq!(store.quantidade(), 2);
        assert_eq!(metricas.snapshot().importados, 2);
        assert!(matches!(
            importador.importar(chave("sku-3"), valor("ghi")),
            Err(ErroArmazem::FalhaInterna(_))
        ));
    }

    #[test]
    fn encerrar_drena_a_fila() {
        let store = Arc::new(ArmazemMemoria::novo());
        let armazem: Arc<dyn Armazem> = store.clone();
        let metricas = Metricas::nova();
        let mut importador =
            Importador::novo(armazem, 4, metricas.clone()).expect("importador");

        let mut confirmacoes = Vec::new();
        for indice in 0..3 {
            confirmacoes.push(
                importador
                    .tentar_importar(
                        chave(&format!("sku-{indice}")),
                        valor(&format!("v{indice}")),
                    )
                    .expect("enfileirar"),
            );
        }
        importador.encerrar().expect("encerrar");
        for confirmacao in confirmacoes {
            confirmacao.aguardar().expect("item drenado");
        }
        assert_eq!(store.quantidade(), 3);
        assert_eq!(metricas.snapshot().importados, 3);
    }

    struct Portao {
        iniciou: SyncSender<()>,
        liberar: Mutex<Receiver<()>>,
    }

    impl Armazem for Portao {
        fn inserir(&self, _chave: Chave, _valor: Valor) -> Resultado<()> {
            let _ = self.iniciou.send(());
            let _ = self.liberar.lock().expect("lock").recv();
            Ok(())
        }

        fn obter(&self, _chave: &Chave) -> Resultado<Valor> {
            Err(ErroArmazem::FalhaInterna("não usado no teste".to_owned()))
        }

        fn remover(&self, _chave: &Chave) -> Resultado<Valor> {
            Err(ErroArmazem::FalhaInterna("não usado no teste".to_owned()))
        }

        fn listar(&self, _prefixo: &str) -> Resultado<Vec<Chave>> {
            Err(ErroArmazem::FalhaInterna("não usado no teste".to_owned()))
        }
    }

    #[test]
    fn fila_cheia_devolve_sobrecarga_sem_bloquear() {
        let (iniciou_tx, iniciou_rx) = mpsc::sync_channel(4);
        let (liberar_tx, liberar_rx) = mpsc::sync_channel(4);
        let armazem: Arc<dyn Armazem> = Arc::new(Portao {
            iniciou: iniciou_tx,
            liberar: Mutex::new(liberar_rx),
        });
        let metricas = Metricas::nova();
        let mut importador =
            Importador::novo(armazem, 1, metricas.clone()).expect("importador");

        let primeira = importador
            .tentar_importar(chave("sku-1"), valor("abc"))
            .expect("primeira aceita");
        iniciou_rx.recv().expect("worker pegou a primeira");

        let segunda = importador
            .tentar_importar(chave("sku-2"), valor("def"))
            .expect("segunda cabe na fila");

        assert!(matches!(
            importador.tentar_importar(chave("sku-3"), valor("ghi")),
            Err(ErroArmazem::Sobrecarga)
        ));

        liberar_tx.send(()).expect("libera primeira");
        primeira.aguardar().expect("primeira confirmada");
        iniciou_rx.recv().expect("worker pegou a segunda");
        liberar_tx.send(()).expect("libera segunda");
        segunda.aguardar().expect("segunda confirmada");

        importador.encerrar().expect("encerrar");
        assert_eq!(metricas.snapshot().importados, 2);
    }
}
