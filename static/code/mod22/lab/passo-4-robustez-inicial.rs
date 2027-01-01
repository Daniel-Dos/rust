// TODO: implemente as pontas de robustez de I/O.
//
// Tarefas:
// 1. Crie `FilaEscrita` com limite em bytes; `enfileirar` falha com fila cheia
//    e quando a escrita já foi encerrada por half-close.
// 2. Implemente `escrever_ate` tratando Write parcial: o que sobrou continua
//    na frente da fila.
// 3. Quando a fila encher, pare de ler da conexão até esvaziar.
// 4. Diferencie EOF com pendentes()==0 (drenar e fechar) de pendentes()>0
//    (truncamento: registrar e descartar).
// 5. Use prazos `Instant` explícitos em vez de sleep.
// 6. Escreva os testes de fila cheia, escrita de 2 em 2 bytes, half-close,
//    EOF limpo, EOF truncado e comparação de prazo.

#![allow(dead_code, unused_variables)]

#[path = "passo-1-protocolo-inicial.rs"]
mod protocolo;

use protocolo::*;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::time::Instant;

/// Fila por conexão. Quando ela enche, o servidor para de ler requisições
/// novas; o TCP se encarrega de segurar o cliente.
pub struct FilaEscrita {
    fila: VecDeque<Vec<u8>>,
    bytes: usize,
    max_bytes: usize,
    encerrada: bool,
}

impl FilaEscrita {
    pub fn nova(max_bytes: usize) -> Self {
        todo!("iniciar a fila vazia com limite em bytes")
    }

    pub fn enfileirar(&mut self, quadro: &Quadro) -> Result<(), &'static str> {
        todo!("recusar se encerrada ou se passar do limite e enfileirar os bytes")
    }

    /// Escreve no máximo `limite` bytes. O `Write` pode aceitar menos do que
    /// isso; o que sobrou continua na frente da fila para o próximo round.
    pub fn escrever_ate<W: Write>(&mut self, destino: &mut W, limite: usize) -> io::Result<usize> {
        todo!("escrever tratando Write parcial e atualizar a frente da fila")
    }

    /// `shutdown(Write)`: não aceita mais quadros, mas o que já está na fila
    /// ainda pode sair.
    pub fn encerrar_escrita(&mut self) {
        todo!("marcar a escrita como encerrada")
    }

    pub fn pendentes(&self) -> usize {
        todo!("devolver o total de bytes ainda na fila")
    }
}

/// Prazo comparado com um `Instant` explícito. Em teste, o "agora" é um valor
/// escolhido, então nada depende de dormir.
fn expirou(prazo: Instant, agora: Instant) -> bool {
    todo!("comparar o instante atual com o prazo")
}
