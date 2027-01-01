//! Testes determinísticos de `Sleep`, `Timeout` e `Selecionar` com relógio
//! manual: nenhum `sleep` real é usado para ordenar os eventos.

use std::future::{pending, ready};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use armazem_runtime::clock::RelogioManual;
use armazem_runtime::reactor::{Ou, Reactor, TempoEsgotado};

struct WakerContador {
    contador: Arc<AtomicUsize>,
}

impl Wake for WakerContador {
    fn wake(self: Arc<Self>) {
        self.contador.fetch_add(1, Ordering::SeqCst);
    }
}

fn waker(contador: Arc<AtomicUsize>) -> Waker {
    Waker::from(Arc::new(WakerContador { contador }))
}

#[test]
fn sleep_so_acorda_quando_relogio_alcanca_prazo() {
    let relogio = Arc::new(RelogioManual::novo());
    let reator = Arc::new(Reactor::novo(relogio.clone()).expect("reactor"));
    let contador = Arc::new(AtomicUsize::new(0));
    let waker = waker(Arc::clone(&contador));
    let mut cx = Context::from_waker(&waker);
    let mut sleep = Box::pin(reator.sleep(Duration::from_millis(50)));

    assert!(sleep.as_mut().poll(&mut cx).is_pending());
    assert_eq!(contador.load(Ordering::SeqCst), 0);

    relogio.avancar(Duration::from_millis(49));
    reator.processar(Some(Duration::ZERO)).expect("processa");
    assert_eq!(contador.load(Ordering::SeqCst), 0);
    assert!(sleep.as_mut().poll(&mut cx).is_pending());

    relogio.avancar(Duration::from_millis(1));
    reator.processar(Some(Duration::ZERO)).expect("processa");
    assert_eq!(contador.load(Ordering::SeqCst), 1);
    assert!(sleep.as_mut().poll(&mut cx).is_ready());
    assert_eq!(reator.proximo_timeout(), None);
}

#[test]
fn timeout_vence_quando_timer_expira() {
    let relogio = Arc::new(RelogioManual::novo());
    let reator = Arc::new(Reactor::novo(relogio.clone()).expect("reactor"));
    let contador = Arc::new(AtomicUsize::new(0));
    let waker = waker(Arc::clone(&contador));
    let mut cx = Context::from_waker(&waker);

    let mut timeout = Box::pin(reator.timeout(Duration::from_millis(10), pending::<()>()));
    assert!(timeout.as_mut().poll(&mut cx).is_pending());

    relogio.avancar(Duration::from_millis(10));
    reator.processar(Some(Duration::ZERO)).expect("processa");
    assert_eq!(contador.load(Ordering::SeqCst), 1);
    assert!(matches!(
        timeout.as_mut().poll(&mut cx),
        Poll::Ready(Err(TempoEsgotado))
    ));
}

#[test]
fn timeout_nao_vence_quando_interno_completa() {
    let relogio = Arc::new(RelogioManual::novo());
    let reator = Arc::new(Reactor::novo(relogio).expect("reactor"));
    let contador = Arc::new(AtomicUsize::new(0));
    let waker = waker(Arc::clone(&contador));
    let mut cx = Context::from_waker(&waker);

    let mut timeout = Box::pin(reator.timeout(Duration::from_secs(1), ready(7)));
    assert!(matches!(
        timeout.as_mut().poll(&mut cx),
        Poll::Ready(Ok(7))
    ));
    assert_eq!(reator.proximo_timeout(), None);
}

#[test]
fn selecionar_devolve_quem_resolver_primeiro() {
    let contador = Arc::new(AtomicUsize::new(0));
    let waker = waker(Arc::clone(&contador));
    let mut cx = Context::from_waker(&waker);

    let mut primeiro = Box::pin(Reactor::selecionar(ready("a"), pending::<()>()));
    assert!(matches!(
        primeiro.as_mut().poll(&mut cx),
        Poll::Ready(Ou::Primeiro("a"))
    ));

    let mut segundo = Box::pin(Reactor::selecionar(pending::<()>(), ready("b")));
    assert!(matches!(
        segundo.as_mut().poll(&mut cx),
        Poll::Ready(Ou::Segundo("b"))
    ));
}
