//! Cancelar um future é dropá-lo. O `Drop` do estado interno roda mesmo que o
//! future nunca tenha chegado a `Ready`.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

struct MarcaDrop(Arc<AtomicUsize>);

impl Drop for MarcaDrop {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct OperacaoPendente {
    _marca: MarcaDrop,
}

impl Future for OperacaoPendente {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        Poll::Pending
    }
}

fn main() {
    let drops = Arc::new(AtomicUsize::new(0));
    let mut operacao = Box::pin(OperacaoPendente {
        _marca: MarcaDrop(Arc::clone(&drops)),
    });

    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    assert!(operacao.as_mut().poll(&mut cx).is_pending());
    println!("antes do drop: drops={}", drops.load(Ordering::SeqCst));

    drop(operacao);
    println!("depois do drop: drops={}", drops.load(Ordering::SeqCst));
}
