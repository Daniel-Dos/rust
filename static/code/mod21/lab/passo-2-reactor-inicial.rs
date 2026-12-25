// TODO: implemente o reactor de I/O e timers sobre `mio`.
//
// Tarefas:
// 1. Crie `Poll`, `Events`, um `mio::Waker` no token reservado 0 e um
//    `AtomicUsize` para gerar tokens únicos.
// 2. Guarde `BinaryHeap<Reverse<(Instant, u64)>>` para timers e mapas de
//    wakers de timers e de tokens de I/O.
// 3. `registrar_fonte`/`deregistrar_fonte` delegam ao `mio::Registry`.
// 4. `registrar_io` acorda na hora se o token já estava marcado pronto.
// 5. `processar(timeout)` faz `poll.poll`, acorda wakers de I/O e timers
//    vencidos, e coleta o próximo prazo para `proximo_timeout`.
// 6. Implemente `Sleep`, `Timeout` e `Selecionar` com `Pin<Box<_>>`; eles são
//    `Unpin` e não precisam de `unsafe`.
// 7. `Sleep` registra o waker no primeiro `poll` pendente e cancela o timer no
//    `Drop`.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use crate::clock::Relogio;

pub struct Reactor;

impl Reactor {
    pub fn novo(_relogio: Arc<dyn Relogio>) -> io::Result<Self> {
        todo!("criar mio::Poll, waker e estado interno")
    }

    pub fn proximo_token(&self) -> mio::Token {
        todo!("gerar token único")
    }

    pub fn acordar(&self) {
        todo!("acordar o mio::Poll")
    }

    pub fn processar(&self, _timeout: Option<Duration>) -> io::Result<usize> {
        todo!("drenar eventos de I/O e timers vencidos")
    }

    pub fn sleep(self: &Arc<Self>, _duracao: Duration) -> Sleep {
        todo!("criar future de sleep")
    }
}

pub struct Sleep;
