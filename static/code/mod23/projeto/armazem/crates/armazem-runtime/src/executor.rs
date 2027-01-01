//! Executor single-thread mínimo com fila de tarefas e `block_on`.
//!
//! A fila de prontas é compartilhada apenas com os `Waker`s (que precisam ser
//! `Send + Sync`). Os futures ficam na thread do executor, em `Rc<RefCell<_>>`,
//! então o executor não é `Send` — o servidor cria o runtime na thread em que
//! vai rodar.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use crate::clock::{Relogio, RelogioReal};
use crate::reactor::{Reactor, bloquear};

const ID_RAIZ: usize = 0;

#[derive(Default)]
struct FilaEstado {
    prontas: VecDeque<usize>,
    agendadas: HashSet<usize>,
}

#[derive(Default)]
struct Fila {
    estado: std::sync::Mutex<FilaEstado>,
}

impl Fila {
    fn enfileirar(&self, id: usize) -> bool {
        let mut estado = bloquear(&self.estado);
        if estado.agendadas.insert(id) {
            estado.prontas.push_back(id);
            true
        } else {
            false
        }
    }

    fn retirar(&self) -> Option<usize> {
        let mut estado = bloquear(&self.estado);
        let id = estado.prontas.pop_front()?;
        estado.agendadas.remove(&id);
        Some(id)
    }
}

struct WakeTarefa {
    id: usize,
    fila: Arc<Fila>,
    reator: Arc<Reactor>,
}

impl WakeTarefa {
    fn acordar(&self) {
        if self.fila.enfileirar(self.id) {
            self.reator.acordar();
        }
    }
}

impl Wake for WakeTarefa {
    fn wake(self: Arc<Self>) {
        self.acordar();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.acordar();
    }
}

#[derive(Default)]
struct TarefasEstado {
    futuros: HashMap<usize, Pin<Box<dyn Future<Output = ()>>>>,
    proximo_id: usize,
}

/// Handle clonável para enfileirar tarefas dentro do executor.
#[derive(Clone)]
pub struct Spawner {
    tarefas: Rc<RefCell<TarefasEstado>>,
    fila: Arc<Fila>,
    reator: Arc<Reactor>,
}

impl Spawner {
    /// Agenda um future destacado. Ele roda até completar ou ser dropado com o
    /// executor.
    pub fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        let id = {
            let mut estado = self.tarefas.borrow_mut();
            let id = estado.proximo_id.max(1);
            estado.proximo_id = id + 1;
            estado.futuros.insert(id, Box::pin(future));
            id
        };
        if self.fila.enfileirar(id) {
            self.reator.acordar();
        }
    }
}

/// Executor single-thread com reactor `mio`.
pub struct Executor {
    tarefas: Rc<RefCell<TarefasEstado>>,
    fila: Arc<Fila>,
    reator: Arc<Reactor>,
}

impl Executor {
    /// Cria um executor com relógio real.
    ///
    /// # Errors
    ///
    /// Retorna erro se o reactor não puder ser criado.
    pub fn novo() -> io::Result<Self> {
        Self::com_relogio(Arc::new(RelogioReal))
    }

    /// Cria um executor com uma fonte de tempo específica.
    ///
    /// # Errors
    ///
    /// Retorna erro se o reactor não puder ser criado.
    pub fn com_relogio(relogio: Arc<dyn Relogio>) -> io::Result<Self> {
        let reator = Arc::new(Reactor::novo(relogio)?);
        Ok(Self {
            tarefas: Rc::new(RefCell::new(TarefasEstado {
                futuros: HashMap::new(),
                proximo_id: 1,
            })),
            fila: Arc::new(Fila::default()),
            reator,
        })
    }

    /// Handle para agendar tarefas antes ou durante o `block_on`.
    #[must_use]
    pub fn spawner(&self) -> Spawner {
        Spawner {
            tarefas: Rc::clone(&self.tarefas),
            fila: Arc::clone(&self.fila),
            reator: Arc::clone(&self.reator),
        }
    }

    /// Atalho para [`Spawner::spawn`].
    pub fn spawn<F>(&mut self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        self.spawner().spawn(future);
    }

    /// Handle do reactor compartilhado com os futures.
    #[must_use]
    pub fn reator(&self) -> Arc<Reactor> {
        Arc::clone(&self.reator)
    }

    /// Executa o future raiz até completar, dirigindo tarefas e o reactor.
    ///
    /// # Panics
    ///
    /// Entra em panic se o `mio::Poll` retornar erro.
    pub fn block_on<F: Future>(&mut self, future: F) -> F::Output {
        let mut raiz = std::pin::pin!(future);
        let waker_raiz = Waker::from(Arc::new(WakeTarefa {
            id: ID_RAIZ,
            fila: Arc::clone(&self.fila),
            reator: Arc::clone(&self.reator),
        }));
        let mut cx_raiz = Context::from_waker(&waker_raiz);
        self.fila.enfileirar(ID_RAIZ);

        loop {
            while let Some(id) = self.fila.retirar() {
                if id == ID_RAIZ {
                    if let Poll::Ready(valor) = raiz.as_mut().poll(&mut cx_raiz) {
                        return valor;
                    }
                    continue;
                }

                let futuro = self.tarefas.borrow_mut().futuros.remove(&id);
                let Some(mut futuro) = futuro else {
                    continue;
                };
                let waker = Waker::from(Arc::new(WakeTarefa {
                    id,
                    fila: Arc::clone(&self.fila),
                    reator: Arc::clone(&self.reator),
                }));
                let mut cx = Context::from_waker(&waker);
                if futuro.as_mut().poll(&mut cx).is_pending() {
                    self.tarefas.borrow_mut().futuros.insert(id, futuro);
                }
            }

            let timeout = self.reator.proximo_timeout();
            self.reator
                .processar(timeout)
                .expect("o reactor mio falhou durante o block_on");
        }
    }
}
