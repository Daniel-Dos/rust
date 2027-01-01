//! Sinal de shutdown/evento de uso único, aguardável por um `Future`.
//!
//! Vários consumidores podem esperar pelo mesmo sinal: todos os `Waker`s
//! registrados são acordados quando o sinal dispara.

use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use crate::reactor::bloquear;

#[derive(Debug, Default)]
struct EstadoSinal {
    disparado: bool,
    wakers: Vec<Waker>,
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

    /// Dispara o sinal e acorda todos os que estiverem esperando.
    ///
    /// Chamadas seguintes são ignoradas.
    pub fn disparar(&self) {
        let wakers = {
            let mut estado = bloquear(&self.estado);
            if estado.disparado {
                return;
            }
            estado.disparado = true;
            std::mem::take(&mut estado.wakers)
        };
        for waker in wakers {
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
                let waker = cx.waker();
                if !estado
                    .wakers
                    .iter()
                    .any(|registrado| registrado.will_wake(waker))
                {
                    estado.wakers.push(waker.clone());
                }
                Poll::Pending
            }
        })
        .await;
    }
}
