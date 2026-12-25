//! Future escrito à mão: cada `poll` avança a máquina de estados e pede para
//! ser chamado de novo pelo `Waker`. O `Context` existe para o future obter o
//! waker de quem está dirigindo a execução.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct TresPassos {
    passo: u8,
}

impl TresPassos {
    fn novo() -> Self {
        Self { passo: 0 }
    }
}

impl Future for TresPassos {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.passo += 1;
        match self.passo {
            1 => {
                println!("poll 1: Pending (pedindo nova chance)");
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            2 => {
                println!("poll 2: Pending (pedindo nova chance)");
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            _ => {
                println!("poll 3: Ready");
                Poll::Ready(42)
            }
        }
    }
}

struct SemFila;

impl Wake for SemFila {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(futuro: F) -> F::Output {
    let waker = Waker::from(Arc::new(SemFila));
    let mut cx = Context::from_waker(&waker);
    let mut futuro = Box::pin(futuro);
    loop {
        match futuro.as_mut().poll(&mut cx) {
            Poll::Ready(valor) => return valor,
            Poll::Pending => continue,
        }
    }
}

fn main() {
    let valor = block_on(TresPassos::novo());
    println!("total={}", valor + 8);
}
