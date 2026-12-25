// TODO: implemente o executor mínimo sem reactor.
//
// Tarefas:
// 1. Crie uma fila de IDs prontos protegida por Mutex.
// 2. Implemente `Wake` para um waker que enfileira o ID da tarefa.
// 3. Guarde os futures em `Rc<RefCell<HashMap<usize, Pin<Box<dyn Future<Output = ()>>>>>>`.
// 4. `spawn` insere o future e enfileira o ID; `spawner()` devolve um handle clonável.
// 5. `block_on` enfileira a raiz no ID 0, processa a fila e re-poll a raiz quando ela é acordada.

use std::future::Future;

pub struct Executor;

impl Executor {
    pub fn novo() -> Self {
        todo!("criar a fila e o mapa de tarefas")
    }

    pub fn block_on<F: Future>(&mut self, _future: F) -> F::Output {
        todo!("dirigir a raiz e as tarefas até a raiz completar")
    }
}
