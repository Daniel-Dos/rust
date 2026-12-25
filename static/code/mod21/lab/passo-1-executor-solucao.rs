//! Executor mínimo da etapa 1 (sem reactor).
//!
//! A fila de prontas é compartilhada com os `Waker`s; os futures ficam na
//! thread do executor em `Rc<RefCell<_>>`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

const ID_RAIZ: usize = 0;

#[derive(Default)]
struct FilaEstado {
    prontas: VecDeque<usize>,
    agendadas: HashSet<usize>,
}

#[derive(Default)]
struct Fila {
    estado: Mutex<FilaEstado>,
}

impl Fila {
    fn bloquear(&self) -> std::sync::MutexGuard<'_, FilaEstado> {
        self.estado
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }

    fn enfileirar(&self, id: usize) -> bool {
        let mut estado = self.bloquear();
        if estado.agendadas.insert(id) {
            estado.prontas.push_back(id);
            true
        } else {
            false
        }
    }

    fn retirar(&self) -> Option<usize> {
        let mut estado = self.bloquear();
        let id = estado.prontas.pop_front()?;
        estado.agendadas.remove(&id);
        Some(id)
    }
}

struct WakeTarefa {
    id: usize,
    fila: Arc<Fila>,
}

impl Wake for WakeTarefa {
    fn wake(self: Arc<Self>) {
        self.fila.enfileirar(self.id);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.fila.enfileirar(self.id);
    }
}

#[derive(Default)]
struct TarefasEstado {
    futuros: HashMap<usize, Pin<Box<dyn Future<Output = ()>>>>,
    proximo_id: usize,
}

#[derive(Clone)]
pub struct Spawner {
    tarefas: Rc<RefCell<TarefasEstado>>,
    fila: Arc<Fila>,
}

impl Spawner {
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
        self.fila.enfileirar(id);
    }
}

pub struct Executor {
    tarefas: Rc<RefCell<TarefasEstado>>,
    fila: Arc<Fila>,
}

impl Executor {
    pub fn novo() -> Self {
        Self {
            tarefas: Rc::new(RefCell::new(TarefasEstado {
                futuros: HashMap::new(),
                proximo_id: 1,
            })),
            fila: Arc::new(Fila::default()),
        }
    }

    pub fn spawner(&self) -> Spawner {
        Spawner {
            tarefas: Rc::clone(&self.tarefas),
            fila: Arc::clone(&self.fila),
        }
    }

    pub fn spawn<F>(&mut self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        self.spawner().spawn(future);
    }

    pub fn block_on<F: Future>(&mut self, future: F) -> F::Output {
        let mut raiz = std::pin::pin!(future);
        let waker_raiz = Waker::from(Arc::new(WakeTarefa {
            id: ID_RAIZ,
            fila: Arc::clone(&self.fila),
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
                }));
                let mut cx = Context::from_waker(&waker);
                if futuro.as_mut().poll(&mut cx).is_pending() {
                    self.tarefas.borrow_mut().futuros.insert(id, futuro);
                }
            }
            std::thread::yield_now();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn root_e_tarefa_rodam() {
        let mut executor = Executor::novo();
        let executou = Arc::new(AtomicBool::new(false));
        let executou_tarefa = Arc::clone(&executou);
        executor.spawn(async move {
            executou_tarefa.store(true, Ordering::SeqCst);
        });
        let resultado = executor.block_on(async { 42 });
        assert_eq!(resultado, 42);
        assert!(executou.load(Ordering::SeqCst));
    }
}
