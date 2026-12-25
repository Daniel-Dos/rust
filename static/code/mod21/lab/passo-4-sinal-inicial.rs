// TODO: implemente um sinal de uso único aguardável por Future.
//
// Tarefas:
// 1. Guarde `{ disparado: bool, waker: Option<Waker> }` em `Arc<Mutex<_>>`.
// 2. `disparar` marca o sinal, toma o waker e o acorda fora do lock.
// 3. `esperar` é um `async fn` com `poll_fn`: devolve `Ready(())` se já
//    disparado; caso contrário guarda o waker e devolve `Pending`.
// 4. `Sinal` é `Clone` para que o listener e as conexões compartilhem o aviso.

use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

#[derive(Clone, Default)]
pub struct Sinal {
    _estado: Arc<Mutex<()>>,
}

impl Sinal {
    pub fn novo() -> Self {
        todo!("estado inicial")
    }

    pub fn disparar(&self) {
        todo!("marcar disparado e acordar o waker")
    }

    pub async fn esperar(&self) {
        poll_fn(|_cx| Poll::<()>::Pending).await
    }
}
