//! Teste determinístico sem runtime: o teste controla cada `poll` e verifica
//! quando o `Waker` foi chamado, sem `sleep` e sem escalonador de verdade.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

struct WakerContador(Arc<AtomicUsize>);

impl Wake for WakerContador {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct UmaVez {
    waker: Option<Waker>,
    pronto: bool,
}

impl Future for UmaVez {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.pronto {
            Poll::Ready(42)
        } else {
            self.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[test]
fn poll_manual_controla_waker_e_resultado() {
    let contador = Arc::new(AtomicUsize::new(0));
    let waker = Waker::from(Arc::new(WakerContador(Arc::clone(&contador))));
    let mut cx = Context::from_waker(&waker);
    let mut futuro = Box::pin(UmaVez {
        waker: None,
        pronto: false,
    });

    assert!(futuro.as_mut().poll(&mut cx).is_pending());
    assert_eq!(contador.load(Ordering::SeqCst), 0);

    futuro.waker.as_ref().expect("waker salvo").wake_by_ref();
    assert_eq!(contador.load(Ordering::SeqCst), 1);

    futuro.pronto = true;
    assert!(matches!(
        futuro.as_mut().poll(&mut cx),
        Poll::Ready(42)
    ));
}
