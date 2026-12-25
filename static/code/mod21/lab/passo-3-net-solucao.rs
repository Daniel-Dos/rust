//! Adaptadores assíncronos de TCP sobre `mio`.
//!
//! Cada socket recebe um `Token` próprio no reactor. As operações tentam a
//! chamada não bloqueante; em `WouldBlock`, registram o `Waker` e devolvem
//! `Poll::Pending` até o reactor avisar que a fonte ficou pronta.

use std::future::poll_fn;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::task::{Context, Poll};

use mio::{Interest, net as mio_net};

use crate::reactor::Reactor;

/// Listener TCP assíncrono.
pub struct TcpListener {
    inner: mio_net::TcpListener,
    reator: Arc<Reactor>,
    token: mio::Token,
}

impl TcpListener {
    /// Cria um listener não bloqueante e o registra no reactor.
    ///
    /// # Errors
    ///
    /// Retorna erro de bind, `set_nonblocking` ou registro no `Poll`.
    pub fn vincular(
        reator: &Arc<Reactor>,
        endereco: impl ToSocketAddrs,
    ) -> io::Result<Self> {
        let listener = std::net::TcpListener::bind(endereco)?;
        listener.set_nonblocking(true)?;
        let mut inner = mio_net::TcpListener::from_std(listener);
        let token = reator.proximo_token();
        reator.registrar_fonte(&mut inner, token, Interest::READABLE)?;
        Ok(Self {
            inner,
            reator: Arc::clone(reator),
            token,
        })
    }

    /// Endereço local efetivamente vinculado.
    ///
    /// # Errors
    ///
    /// Retorna erro do `local_addr`.
    pub fn endereco(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }

    /// Aceita a próxima conexão, esperando readiness quando não houver nenhuma
    /// pronta.
    ///
    /// # Errors
    ///
    /// Propaga erros do `accept`.
    pub async fn aceitar(&self) -> io::Result<(TcpStream, SocketAddr)> {
        poll_fn(|cx| self.poll_aceitar(cx)).await
    }

    fn poll_aceitar(&self, cx: &mut Context<'_>) -> Poll<io::Result<(TcpStream, SocketAddr)>> {
        loop {
            match self.inner.accept() {
                Ok((stream, endereco)) => {
                    self.reator.remover_io(self.token);
                    return Poll::Ready(
                        TcpStream::de_mio(stream, Arc::clone(&self.reator))
                            .map(|stream| (stream, endereco)),
                    );
                }
                Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                    self.reator.registrar_io(self.token, cx.waker().clone());
                    // Recheca depois de registrar para não perder um evento
                    // que tenha chegado entre a primeira tentativa e o registro.
                    match self.inner.accept() {
                        Ok((stream, endereco)) => {
                            self.reator.remover_io(self.token);
                            return Poll::Ready(
                                TcpStream::de_mio(stream, Arc::clone(&self.reator))
                                    .map(|stream| (stream, endereco)),
                            );
                        }
                        Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                            return Poll::Pending;
                        }
                        Err(erro) => return Poll::Ready(Err(erro)),
                    }
                }
                Err(erro) => return Poll::Ready(Err(erro)),
            }
        }
    }
}

impl Drop for TcpListener {
    fn drop(&mut self) {
        let _ = self.reator.deregistrar_fonte(&mut self.inner);
        self.reator.remover_io(self.token);
    }
}

/// Stream TCP assíncrono.
pub struct TcpStream {
    inner: mio_net::TcpStream,
    reator: Arc<Reactor>,
    token: mio::Token,
}

impl TcpStream {
    fn de_mio(mut inner: mio_net::TcpStream, reator: Arc<Reactor>) -> io::Result<Self> {
        let token = reator.proximo_token();
        reator.registrar_fonte(
            &mut inner,
            token,
            Interest::READABLE | Interest::WRITABLE,
        )?;
        Ok(Self {
            inner,
            reator,
            token,
        })
    }

    /// Lê até `buf.len()` bytes, esperando readiness quando seria bloqueante.
    ///
    /// # Errors
    ///
    /// Propaga erros do `read`.
    pub async fn ler(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        poll_fn(|cx| self.poll_ler(buf, cx)).await
    }

    fn poll_ler(&mut self, buf: &mut [u8], cx: &mut Context<'_>) -> Poll<io::Result<usize>> {
        loop {
            match self.inner.read(buf) {
                Ok(lidos) => {
                    self.reator.remover_io(self.token);
                    return Poll::Ready(Ok(lidos));
                }
                Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                    self.reator.registrar_io(self.token, cx.waker().clone());
                    match self.inner.read(buf) {
                        Ok(lidos) => {
                            self.reator.remover_io(self.token);
                            return Poll::Ready(Ok(lidos));
                        }
                        Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                            return Poll::Pending;
                        }
                        Err(erro) => return Poll::Ready(Err(erro)),
                    }
                }
                Err(erro) => return Poll::Ready(Err(erro)),
            }
        }
    }

    /// Escreve até `buf.len()` bytes, esperando readiness quando seria
    /// bloqueante.
    ///
    /// # Errors
    ///
    /// Propaga erros do `write`.
    pub async fn escrever(&mut self, buf: &[u8]) -> io::Result<usize> {
        poll_fn(|cx| self.poll_escrever(buf, cx)).await
    }

    fn poll_escrever(
        &mut self,
        buf: &[u8],
        cx: &mut Context<'_>,
    ) -> Poll<io::Result<usize>> {
        loop {
            match self.inner.write(buf) {
                Ok(escritos) => {
                    self.reator.remover_io(self.token);
                    return Poll::Ready(Ok(escritos));
                }
                Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                    self.reator.registrar_io(self.token, cx.waker().clone());
                    match self.inner.write(buf) {
                        Ok(escritos) => {
                            self.reator.remover_io(self.token);
                            return Poll::Ready(Ok(escritos));
                        }
                        Err(erro) if erro.kind() == io::ErrorKind::WouldBlock => {
                            return Poll::Pending;
                        }
                        Err(erro) => return Poll::Ready(Err(erro)),
                    }
                }
                Err(erro) => return Poll::Ready(Err(erro)),
            }
        }
    }

    /// Escreve todos os bytes, repetindo em escritas parciais.
    ///
    /// # Errors
    ///
    /// Propaga erros do `write` ou retorna `WriteZero` se a escrita retornar 0.
    pub async fn escrever_tudo(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            let escritos = self.escrever(bytes).await?;
            if escritos == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "escrita retornou zero bytes",
                ));
            }
            bytes = &bytes[escritos..];
        }
        Ok(())
    }
}

impl Drop for TcpStream {
    fn drop(&mut self) {
        let _ = self.reator.deregistrar_fonte(&mut self.inner);
        self.reator.remover_io(self.token);
    }
}
