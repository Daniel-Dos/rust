//! Passo 4 do laboratório: fila de escrita limitada, escrita parcial,
//! half-close e detecção de truncamento.
//!
//! Rode os testes com
//! `rustc --edition 2024 --test passo-4-robustez-solucao.rs`.

#[path = "passo-1-protocolo-solucao.rs"]
mod protocolo;

use protocolo::*;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::time::{Duration, Instant};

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
        Self { fila: VecDeque::new(), bytes: 0, max_bytes, encerrada: false }
    }

    pub fn enfileirar(&mut self, quadro: &Quadro) -> Result<(), &'static str> {
        if self.encerrada {
            return Err("half-close: escrita encerrada");
        }
        let bytes = quadro.codificar().map_err(|_| "quadro nao codifica")?;
        if self.bytes + bytes.len() > self.max_bytes {
            return Err("fila cheia: pare de ler ate esvaziar");
        }
        self.bytes += bytes.len();
        self.fila.push_back(bytes);
        Ok(())
    }

    /// Escreve no máximo `limite` bytes. O `Write` pode aceitar menos do que
    /// isso; o que sobrou continua na frente da fila para o próximo round.
    pub fn escrever_ate<W: Write>(&mut self, destino: &mut W, limite: usize) -> io::Result<usize> {
        let mut restante = limite;
        let mut total = 0;
        while restante > 0 {
            let Some(frente) = self.fila.front_mut() else { break };
            let n = frente.len().min(restante);
            let escrito = destino.write(&frente[..n])?;
            if escrito == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            frente.drain(..escrito);
            total += escrito;
            restante -= escrito;
            if frente.is_empty() {
                self.fila.pop_front();
            }
        }
        self.bytes -= total;
        Ok(total)
    }

    /// `shutdown(Write)`: não aceita mais quadros, mas o que já está na fila
    /// ainda pode sair.
    pub fn encerrar_escrita(&mut self) {
        self.encerrada = true;
    }

    pub fn pendentes(&self) -> usize {
        self.bytes
    }
}

/// Aceita poucos bytes por write, como um socket com o buffer quase cheio.
struct DestinoParcial {
    saida: Vec<u8>,
    por_vez: usize,
}

impl Write for DestinoParcial {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = buf.len().min(self.por_vez);
        self.saida.extend_from_slice(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Prazo comparado com um `Instant` explícito. Em teste, o "agora" é um valor
/// escolhido, então nada depende de dormir.
fn expirou(prazo: Instant, agora: Instant) -> bool {
    agora >= prazo
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ok(id: u32) -> Quadro {
        Quadro::novo(versao::V1, opcode::OK, id, Vec::new())
    }

    #[test]
    fn fila_cheia_recusa_ate_esvaziar() {
        let mut fila = FilaEscrita::nova(32);
        assert!(fila.enfileirar(&ok(1)).is_ok());
        assert!(fila.enfileirar(&ok(2)).is_ok());
        assert_eq!(fila.enfileirar(&ok(3)), Err("fila cheia: pare de ler ate esvaziar"));
        let mut destino = DestinoParcial { saida: Vec::new(), por_vez: 64 };
        while fila.pendentes() > 0 {
            fila.escrever_ate(&mut destino, 128).unwrap();
        }
        assert!(fila.enfileirar(&ok(3)).is_ok());
    }

    #[test]
    fn escrita_parcial_reconstroi_os_quadros_no_receptor() {
        let mut fila = FilaEscrita::nova(512);
        let enviados: Vec<Quadro> = (1..=5)
            .map(|id| Quadro::novo(versao::V1, opcode::PUT, id, codificar_put(b"k", b"v").unwrap()))
            .collect();
        for q in &enviados {
            fila.enfileirar(q).unwrap();
        }
        let mut destino = DestinoParcial { saida: Vec::new(), por_vez: 2 };
        let mut rodadas = 0;
        while fila.pendentes() > 0 {
            fila.escrever_ate(&mut destino, 7).unwrap();
            rodadas += 1;
        }
        assert!(rodadas > enviados.len());
        let mut dec = Decodificador::novo();
        let recebidos = dec.alimentar(&destino.saida).unwrap();
        assert_eq!(recebidos, enviados);
        assert_eq!(dec.pendentes(), 0);
    }

    #[test]
    fn half_close_bloqueia_enfileirar_mas_esvazia_o_que_ja_existe() {
        let mut fila = FilaEscrita::nova(256);
        fila.enfileirar(&ok(1)).unwrap();
        fila.encerrar_escrita();
        assert_eq!(fila.enfileirar(&ok(2)), Err("half-close: escrita encerrada"));
        let mut destino = DestinoParcial { saida: Vec::new(), por_vez: 100 };
        assert_eq!(fila.escrever_ate(&mut destino, 100).unwrap(), 16);
        assert_eq!(fila.pendentes(), 0);
    }

    #[test]
    fn eof_com_bytes_pendentes_e_truncamento() {
        let bytes = ok(1).codificar().unwrap();
        let mut limpo = Decodificador::novo();
        assert_eq!(limpo.alimentar(&bytes).unwrap().len(), 1);
        assert_eq!(limpo.pendentes(), 0);

        let mut truncado = Decodificador::novo();
        assert!(truncado.alimentar(&bytes[..bytes.len() - 3]).unwrap().is_empty());
        assert_eq!(truncado.pendentes(), 13);
    }

    #[test]
    fn prazo_e_comparado_sem_dormir() {
        let base = Instant::now();
        let prazo = base + Duration::from_millis(250);
        assert!(!expirou(prazo, base + Duration::from_millis(249)));
        assert!(expirou(prazo, base + Duration::from_millis(250)));
    }
}
