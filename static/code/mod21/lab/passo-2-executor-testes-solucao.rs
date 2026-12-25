//! Testes do executor mínimo: fila, spawn, wake de outra thread e cancelamento
//! por `Drop` do executor.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

use armazem_runtime::executor::Executor;
use armazem_runtime::sinal::Sinal;

#[test]
fn block_on_dirige_future_raiz() {
    let mut executor = Executor::novo().expect("executor");
    let resultado = executor.block_on(async { 20 + 22 });
    assert_eq!(resultado, 42);
}

#[test]
fn spawn_executa_tarefa_e_acorda_o_future_raiz() {
    let mut executor = Executor::novo().expect("executor");
    let spawner = executor.spawner();
    let sinal = Sinal::novo();
    let executou = Arc::new(AtomicBool::new(false));

    let sinal_tarefa = sinal.clone();
    let executou_tarefa = Arc::clone(&executou);
    spawner.spawn(async move {
        executou_tarefa.store(true, Ordering::SeqCst);
        sinal_tarefa.disparar();
    });

    let sinal_raiz = sinal.clone();
    executor.block_on(async move {
        sinal_raiz.esperar().await;
    });
    assert!(executou.load(Ordering::SeqCst));
}

#[test]
fn waker_de_outra_thread_acorda_o_block_on() {
    let mut executor = Executor::novo().expect("executor");
    let (envia_waker, recebe_waker) = mpsc::sync_channel::<Waker>(1);

    let outro = thread::spawn(move || {
        let waker = recebe_waker.recv().expect("waker enviado");
        waker.wake();
    });

    let resultado = executor.block_on(async move {
        let mut tentativas = 0;
        std::future::poll_fn(move |cx| {
            tentativas += 1;
            if tentativas == 1 {
                envia_waker.send(cx.waker().clone()).expect("envia waker");
                Poll::Pending
            } else {
                Poll::Ready(42)
            }
        })
        .await
    });

    outro.join().expect("thread sem panic");
    assert_eq!(resultado, 42);
}

#[test]
fn drop_do_executor_cancela_tarefa_pendente() {
    let cancelou = Arc::new(AtomicBool::new(false));
    let cancelou_tarefa = Arc::clone(&cancelou);

    struct MarcaDrop(Arc<AtomicBool>);
    impl Drop for MarcaDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    struct Pendente(MarcaDrop);
    impl Future for Pendente {
        type Output = ();
        fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
            Poll::Pending
        }
    }

    let mut executor = Executor::novo().expect("executor");
    let spawner = executor.spawner();
    spawner.spawn(async move {
        let _marca = MarcaDrop(cancelou_tarefa);
        std::future::pending::<()>().await;
    });

    executor.block_on(async {});
    drop(spawner);
    drop(executor);
    assert!(cancelou.load(Ordering::SeqCst));
}

#[test]
fn sleep_entrega_controle_ao_reator() {
    let mut executor = Executor::novo().expect("executor");
    let reator = executor.reator();
    executor.block_on(async move {
        reator.sleep(Duration::from_millis(1)).await;
    });
}
