// TODO: implemente os adaptadores TCP assíncronos sobre o reactor.
//
// Tarefas:
// 1. `TcpListener::vincular` cria um `std::net::TcpListener`, marca
//    não bloqueante, converte para `mio::net::TcpListener`, gera um token e
//    registra `Interest::READABLE` no reactor.
// 2. `aceitar` tenta `accept`; em `WouldBlock`, registra o waker, recheca e só
//    então devolve `Pending`. O stream aceito ganha um token e é registrado.
// 3. `TcpStream::ler` e `escrever` repetem o mesmo padrão em `WouldBlock`.
// 4. `escrever_tudo` looping até consumir o buffer, tratando escrita parcial.
// 5. No `Drop`, remova a fonte do `Poll` e o waker do token.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::Arc;

use crate::reactor::Reactor;

pub struct TcpListener;

impl TcpListener {
    pub fn vincular(_reator: &Arc<Reactor>, _endereco: impl ToSocketAddrs) -> io::Result<Self> {
        todo!("bind + nonblocking + register")
    }

    pub fn endereco(&self) -> io::Result<SocketAddr> {
        todo!("devolver local_addr")
    }

    pub async fn aceitar(&self) -> io::Result<(TcpStream, SocketAddr)> {
        todo!("aceitar conexão esperando readiness")
    }
}
