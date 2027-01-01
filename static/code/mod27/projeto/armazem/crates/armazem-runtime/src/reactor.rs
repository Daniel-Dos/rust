//! Reactor de I/O e timers sobre `mio`.
//!
//! O reactor traduz eventos de readiness e deadlines vencidos em `Waker::wake`.
//! Ele não executa futures: quem faz isso é o [`crate::executor::Executor`].

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use mio::event::Source;
use mio::{Events, Interest, Poll as MioPoll, Token, Waker as MioWaker};

use crate::clock::{Relogio, RelogioReal};

const TOKEN_ACORDAR: Token = Token(0);

pub(crate) fn bloquear<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
}

#[derive(Default)]
struct EstadoReator {
    timers: BinaryHeap<Reverse<(Instant, u64)>>,
    waker_timers: HashMap<u64, Waker>,
    proximo_timer: u64,
    wakers_io: HashMap<Token, Waker>,
    prontos_io: HashSet<Token>,
}

/// Reactor compartilhável entre o executor e as tarefas.
pub struct Reactor {
    poll: Mutex<MioPoll>,
    acordar: MioWaker,
    estado: Mutex<EstadoReator>,
    relogio: Arc<dyn Relogio>,
    proximo_token: AtomicUsize,
}

impl Reactor {
    /// Cria um reactor com o relógio informado.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O se o `mio::Poll` ou o waker não puderem ser criados.
    pub fn novo(relogio: Arc<dyn Relogio>) -> io::Result<Self> {
        let poll = MioPoll::new()?;
        let acordar = MioWaker::new(poll.registry(), TOKEN_ACORDAR)?;
        Ok(Self {
            poll: Mutex::new(poll),
            acordar,
            estado: Mutex::new(EstadoReator::default()),
            relogio,
            proximo_token: AtomicUsize::new(1),
        })
    }

    /// Cria um reactor com `RelogioReal`.
    ///
    /// # Errors
    ///
    /// Repassa o erro de criação do `mio::Poll`.
    pub fn com_relogio_real() -> io::Result<Self> {
        Self::novo(Arc::new(RelogioReal))
    }

    /// Gera um token único para uma fonte de I/O.
    #[must_use]
    pub fn proximo_token(&self) -> Token {
        Token(self.proximo_token.fetch_add(1, Ordering::Relaxed))
    }

    /// Acorda o `mio::Poll` para que ele reveja eventos e timers.
    pub fn acordar(&self) {
        let _ = self.acordar.wake();
    }

    /// Registra uma fonte de I/O no `Poll`.
    ///
    /// # Errors
    ///
    /// Retorna o erro do `mio::Registry::register`.
    pub fn registrar_fonte<S: Source>(
        &self,
        fonte: &mut S,
        token: Token,
        interesse: Interest,
    ) -> io::Result<()> {
        let poll = bloquear(&self.poll);
        poll.registry().register(fonte, token, interesse)
    }

    /// Remove uma fonte de I/O do `Poll`.
    ///
    /// # Errors
    ///
    /// Retorna o erro do `mio::Registry::deregister`.
    pub fn deregistrar_fonte<S: Source>(&self, fonte: &mut S) -> io::Result<()> {
        let poll = bloquear(&self.poll);
        poll.registry().deregister(fonte)
    }

    /// Associa um waker a um token de I/O.
    ///
    /// Se o token já foi visto pronto antes de o waker ser registrado, o waker
    /// é acordado imediatamente para evitar perder o evento.
    pub fn registrar_io(&self, token: Token, waker: Waker) {
        let pronto = {
            let mut estado = bloquear(&self.estado);
            if estado.prontos_io.remove(&token) {
                true
            } else {
                estado.wakers_io.insert(token, waker.clone());
                false
            }
        };
        if pronto {
            waker.wake();
        }
    }

    /// Remove o waker associado a um token.
    pub fn remover_io(&self, token: Token) {
        let mut estado = bloquear(&self.estado);
        estado.wakers_io.remove(&token);
    }

    /// Processa eventos de I/O e timers vencidos, acordando os wakers.
    ///
    /// `timeout` é quanto o `poll` pode bloquear; `None` bloqueia até um evento
    /// ou até [`Self::acordar`].
    ///
    /// # Errors
    ///
    /// Retorna o erro de `mio::Poll::poll`.
    pub fn processar(&self, timeout: Option<Duration>) -> io::Result<usize> {
        let mut eventos = Events::with_capacity(128);
        {
            let mut poll = bloquear(&self.poll);
            poll.poll(&mut eventos, timeout)?;
        }

        let mut acordados = Vec::new();
        {
            let mut estado = bloquear(&self.estado);
            for evento in &eventos {
                let token = evento.token();
                if token == TOKEN_ACORDAR {
                    continue;
                }
                if let Some(waker) = estado.wakers_io.remove(&token) {
                    acordados.push(waker);
                } else {
                    estado.prontos_io.insert(token);
                }
            }

            let agora = self.relogio.agora();
            while let Some(Reverse((deadline, id))) = estado.timers.peek().copied() {
                if deadline > agora {
                    break;
                }
                estado.timers.pop();
                if let Some(waker) = estado.waker_timers.remove(&id) {
                    acordados.push(waker);
                }
            }
        }

        let quantidade = acordados.len();
        for waker in acordados {
            waker.wake();
        }
        Ok(quantidade)
    }

    /// Duração até o próximo timer, já limitada pelo relógio.
    #[must_use]
    pub fn proximo_timeout(&self) -> Option<Duration> {
        let mut estado = bloquear(&self.estado);
        loop {
            let Some(Reverse((deadline, id))) = estado.timers.peek().copied() else {
                return None;
            };
            if !estado.waker_timers.contains_key(&id) {
                estado.timers.pop();
                continue;
            }
            let restante = deadline.saturating_duration_since(self.relogio.agora());
            return Some(self.relogio.limitar_espera(restante));
        }
    }

    pub(crate) fn registrar_timer(&self, deadline: Instant, waker: Waker) -> u64 {
        let mut estado = bloquear(&self.estado);
        let id = estado.proximo_timer;
        estado.proximo_timer = estado.proximo_timer.wrapping_add(1);
        estado.timers.push(Reverse((deadline, id)));
        estado.waker_timers.insert(id, waker);
        id
    }

    pub(crate) fn cancelar_timer(&self, id: u64) {
        let mut estado = bloquear(&self.estado);
        estado.waker_timers.remove(&id);
    }

    pub(crate) fn agora(&self) -> Instant {
        self.relogio.agora()
    }

    /// Cria um future que resolve depois de `duracao` segundo o relógio do
    /// reactor.
    #[must_use]
    pub fn sleep(self: &Arc<Self>, duracao: Duration) -> Sleep {
        Sleep::novo(Arc::clone(self), duracao)
    }

    /// Envolve um future com um limite de tempo.
    #[must_use]
    pub fn timeout<F: Future>(self: &Arc<Self>, duracao: Duration, future: F) -> Timeout<F> {
        Timeout::novo(Arc::clone(self), duracao, future)
    }

    /// Corrida entre dois futures: quem resolver primeiro vence e o outro é
    /// dropado (cancelado).
    #[must_use]
    pub fn selecionar<A: Future, B: Future>(primeiro: A, segundo: B) -> Selecionar<A, B> {
        Selecionar::novo(primeiro, segundo)
    }
}

/// Future de espera por um prazo.
pub struct Sleep {
    reator: Arc<Reactor>,
    deadline: Instant,
    id: Option<u64>,
}

impl Sleep {
    fn novo(reator: Arc<Reactor>, duracao: Duration) -> Self {
        let deadline = reator.agora() + duracao;
        Self {
            reator,
            deadline,
            id: None,
        }
    }

    /// Prazo configurado para este `Sleep`.
    #[must_use]
    pub fn deadline(&self) -> Instant {
        self.deadline
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        if this.reator.agora() >= this.deadline {
            if let Some(id) = this.id.take() {
                this.reator.cancelar_timer(id);
            }
            return Poll::Ready(());
        }
        if this.id.is_none() {
            this.id = Some(
                this.reator
                    .registrar_timer(this.deadline, cx.waker().clone()),
            );
        }
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.reator.cancelar_timer(id);
        }
    }
}

/// Erro retornado quando um [`Timeout`] expira.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempoEsgotado;

impl std::fmt::Display for TempoEsgotado {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("tempo esgotado")
    }
}

impl std::error::Error for TempoEsgotado {}

/// Future que limita quanto tempo o future interno pode levar.
pub struct Timeout<F> {
    interno: Pin<Box<F>>,
    sleep: Pin<Box<Sleep>>,
}

impl<F: Future> Timeout<F> {
    fn novo(reator: Arc<Reactor>, duracao: Duration, futuro: F) -> Self {
        Self {
            interno: Box::pin(futuro),
            sleep: Box::pin(reator.sleep(duracao)),
        }
    }
}

impl<F: Future> Future for Timeout<F> {
    type Output = Result<F::Output, TempoEsgotado>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Poll::Ready(valor) = this.interno.as_mut().poll(cx) {
            return Poll::Ready(Ok(valor));
        }
        if this.sleep.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(TempoEsgotado));
        }
        Poll::Pending
    }
}

/// Resultado de um [`Selecionar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ou<A, B> {
    Primeiro(A),
    Segundo(B),
}

/// Corrida entre dois futures; o perdedor é dropado.
pub struct Selecionar<A, B> {
    primeiro: Pin<Box<A>>,
    segundo: Pin<Box<B>>,
    primeiro_vez: bool,
}

impl<A: Future, B: Future> Selecionar<A, B> {
    fn novo(primeiro: A, segundo: B) -> Self {
        Self {
            primeiro: Box::pin(primeiro),
            segundo: Box::pin(segundo),
            primeiro_vez: true,
        }
    }
}

impl<A: Future, B: Future> Future for Selecionar<A, B> {
    type Output = Ou<A::Output, B::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.primeiro_vez {
            if let Poll::Ready(valor) = this.primeiro.as_mut().poll(cx) {
                return Poll::Ready(Ou::Primeiro(valor));
            }
            if let Poll::Ready(valor) = this.segundo.as_mut().poll(cx) {
                return Poll::Ready(Ou::Segundo(valor));
            }
        } else {
            if let Poll::Ready(valor) = this.segundo.as_mut().poll(cx) {
                return Poll::Ready(Ou::Segundo(valor));
            }
            if let Poll::Ready(valor) = this.primeiro.as_mut().poll(cx) {
                return Poll::Ready(Ou::Primeiro(valor));
            }
        }
        this.primeiro_vez = !this.primeiro_vez;
        Poll::Pending
    }
}
