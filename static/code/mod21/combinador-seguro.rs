//! Combinador `Par` sem `unsafe`: os futures internos ficam em `Pin<Box<_>>` e
//! os resultados parciais em `Box`, então `Par` é `Unpin` e pode ser projetado
//! com `get_mut`.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Par<A: Future, B: Future> {
    primeiro: Option<Pin<Box<A>>>,
    segundo: Option<Pin<Box<B>>>,
    resultado_a: Option<Box<A::Output>>,
    resultado_b: Option<Box<B::Output>>,
}

impl<A: Future, B: Future> Par<A, B> {
    fn novo(primeiro: A, segundo: B) -> Self {
        Self {
            primeiro: Some(Box::pin(primeiro)),
            segundo: Some(Box::pin(segundo)),
            resultado_a: None,
            resultado_b: None,
        }
    }
}

impl<A: Future, B: Future> Future for Par<A, B> {
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if this.resultado_a.is_none()
            && let Some(futuro) = this.primeiro.as_mut()
            && let Poll::Ready(valor) = futuro.as_mut().poll(cx)
        {
            this.resultado_a = Some(Box::new(valor));
            this.primeiro = None;
        }

        if this.resultado_b.is_none()
            && let Some(futuro) = this.segundo.as_mut()
            && let Poll::Ready(valor) = futuro.as_mut().poll(cx)
        {
            this.resultado_b = Some(Box::new(valor));
            this.segundo = None;
        }

        match (this.resultado_a.take(), this.resultado_b.take()) {
            (Some(a), Some(b)) => Poll::Ready((*a, *b)),
            (a, b) => {
                this.resultado_a = a;
                this.resultado_b = b;
                Poll::Pending
            }
        }
    }
}

struct CedeUmaVez(bool);

impl Future for CedeUmaVez {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct SemFila;

impl Wake for SemFila {
    fn wake(self: Arc<Self>) {}
}

fn main() {
    let mut par = Box::pin(Par::novo(
        async {
            CedeUmaVez(false).await;
            20
        },
        async { 22 },
    ));

    let waker = Waker::from(Arc::new(SemFila));
    let mut cx = Context::from_waker(&waker);
    let resultado = loop {
        if let Poll::Ready(valor) = par.as_mut().poll(&mut cx) {
            break valor;
        }
    };
    println!("a={} b={}", resultado.0, resultado.1);
    println!("soma={}", resultado.0 + resultado.1);
}
