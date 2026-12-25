//! Executor mínimo: uma fila de IDs prontos, um `Waker` que enfileira o ID da
//! tarefa e um laço que chama `poll` enquanto houver trabalho.

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

struct TarefaWaker {
    id: usize,
    fila: Arc<Mutex<VecDeque<usize>>>,
}

impl Wake for TarefaWaker {
    fn wake(self: Arc<Self>) {
        self.fila.lock().expect("fila").push_back(self.id);
    }
}

struct CedeVez {
    ja_cedeu: bool,
}

impl CedeVez {
    fn novo() -> Self {
        Self { ja_cedeu: false }
    }
}

impl Future for CedeVez {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.ja_cedeu {
            Poll::Ready(())
        } else {
            self.ja_cedeu = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn main() {
    let fila = Arc::new(Mutex::new(VecDeque::from([0_usize])));
    let waker = Waker::from(Arc::new(TarefaWaker {
        id: 0,
        fila: Arc::clone(&fila),
    }));
    let mut cx = Context::from_waker(&waker);
    let mut futuro = Box::pin(async {
        CedeVez::novo().await;
        CedeVez::novo().await;
        20 + 22
    });

    let mut polls = 0_u32;
    let resultado = loop {
        let Some(_id) = fila.lock().expect("fila").pop_front() else {
            continue;
        };
        polls += 1;
        if let Poll::Ready(valor) = futuro.as_mut().poll(&mut cx) {
            break valor;
        }
    };

    println!("resultado={resultado}");
    println!("polls={polls}");
}
