//! Sinal de shutdown/evento de uso único, aguardável por um `Future`.

use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use crate::reactor::bloquear;

#[derive(Debug, Default)]
struct EstadoSinal {
    disparado: bool,
    waker: Option<Waker>,
}

/// Handle clonável de um sinal de uso único.
#[derive(Debug, Clone, Default)]
pub struct Sinal {
    estado: Arc<Mutex<EstadoSinal>>,
}

impl Sinal {
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    /// Dispara o sinal e acorda quem estiver esperando.
    ///
    /// Chamadas seguintes são ignoradas.
    pub fn disparar(&self) {
        let waker = {
            let mut estado = bloquear(&self.estado);
            if estado.disparado {
                return;
            }
            estado.disparado = true;
            estado.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Retorna `true` se o sinal já foi disparado.
    #[must_use]
    pub fn disparado(&self) -> bool {
        bloquear(&self.estado).disparado
    }

    /// Future que resolve quando o sinal for disparado.
    pub async fn esperar(&self) {
        poll_fn(|cx| {
            let mut estado = bloquear(&self.estado);
            if estado.disparado {
                Poll::Ready(())
            } else {
                estado.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}
