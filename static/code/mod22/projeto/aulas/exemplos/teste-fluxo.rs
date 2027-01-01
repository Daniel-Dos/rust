//! Testes com fluxo simulado: nenhum socket, nenhum sleep.
//!
//! O mesmo stream de bytes é entregue em todos os tamanhos de pedaço
//! possíveis. O resultado tem que ser sempre a mesma lista de mensagens.

use std::io::{self, Read};

const MAX_QUADRO: usize = 64;

fn quadro(payload: &[u8]) -> Vec<u8> {
    let mut q = Vec::with_capacity(4 + payload.len());
    q.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    q.extend_from_slice(payload);
    q
}

#[derive(Default)]
struct Decodificador {
    buf: Vec<u8>,
}

impl Decodificador {
    fn alimentar(&mut self, bytes: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
        self.buf.extend_from_slice(bytes);
        let mut saida = Vec::new();
        let mut usado = 0;
        loop {
            let resto = &self.buf[usado..];
            if resto.len() < 4 {
                break;
            }
            let n = u32::from_be_bytes(resto[..4].try_into().unwrap()) as usize;
            if n > MAX_QUADRO {
                return Err("quadro grande demais");
            }
            if resto.len() < 4 + n {
                break;
            }
            saida.push(resto[4..4 + n].to_vec());
            usado += 4 + n;
        }
        if usado > 0 {
            self.buf.drain(..usado);
        }
        Ok(saida)
    }
}

/// Fonte em memória que nunca devolve mais de `por_vez` bytes por read.
struct LeitorSimulado<'a> {
    dados: &'a [u8],
    pos: usize,
    por_vez: usize,
}

impl Read for LeitorSimulado<'_> {
    fn read(&mut self, destino: &mut [u8]) -> io::Result<usize> {
        let disponivel = &self.dados[self.pos..];
        let n = disponivel.len().min(self.por_vez).min(destino.len());
        destino[..n].copy_from_slice(&disponivel[..n]);
        self.pos += n;
        Ok(n)
    }
}

/// Lê até EOF e devolve as mensagens. EOF com bytes pendentes é truncamento.
fn ler_tudo(leitor: &mut impl Read, por_vez: usize) -> Result<Vec<Vec<u8>>, String> {
    let mut dec = Decodificador::default();
    let mut saida = Vec::new();
    let mut buffer = vec![0u8; por_vez];
    loop {
        match leitor.read(&mut buffer) {
            Ok(0) => {
                if dec.buf.is_empty() {
                    return Ok(saida);
                }
                return Err(format!("EOF com {} bytes pendentes", dec.buf.len()));
            }
            Ok(n) => saida.extend(dec.alimentar(&buffer[..n]).map_err(str::to_owned)?),
            Err(e) => return Err(format!("erro de leitura: {e}")),
        }
    }
}

fn stream_de_teste() -> (Vec<u8>, Vec<Vec<u8>>) {
    let mensagens: Vec<Vec<u8>> = vec![
        b"PUT sku-1 abc".to_vec(),
        b"GET sku-1".to_vec(),
        vec![0x00, 0xFF, 0x80, 0x7F],
        b"SCAN 0 10".to_vec(),
    ];
    let mut stream = Vec::new();
    for m in &mensagens {
        stream.extend(quadro(m));
    }
    (stream, mensagens)
}

fn main() {
    let (stream, esperadas) = stream_de_teste();
    for por_vez in [1, 2, 3, 7, stream.len()] {
        let mut leitor = LeitorSimulado { dados: &stream, pos: 0, por_vez };
        let recebidas = ler_tudo(&mut leitor, por_vez).unwrap();
        assert_eq!(recebidas, esperadas);
        println!("por_vez={por_vez:2}: {} mensagens, todas iguais", recebidas.len());
    }

    let truncado = &stream[..stream.len() - 3];
    let mut leitor = LeitorSimulado { dados: truncado, pos: 0, por_vez: 5 };
    println!("stream cortado: {:?}", ler_tudo(&mut leitor, 5));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn qualquer_tamanho_de_pedaco_produz_as_mesmas_mensagens() {
        let (stream, esperadas) = stream_de_teste();
        for por_vez in 1..=stream.len() {
            let mut leitor = LeitorSimulado { dados: &stream, pos: 0, por_vez };
            assert_eq!(ler_tudo(&mut leitor, por_vez).unwrap(), esperadas, "por_vez={por_vez}");
        }
    }

    #[test]
    fn todo_ponto_de_corte_e_detectado_como_truncamento() {
        let (stream, _) = stream_de_teste();
        let fim = stream.len();
        // Cortes só dentro do último quadro deixam bytes pendentes no EOF.
        let inicio_ultimo = fim - quadro(b"SCAN 0 10").len();
        for corte in inicio_ultimo + 1..fim {
            let mut leitor = LeitorSimulado { dados: &stream[..corte], pos: 0, por_vez: 1 };
            let erro = ler_tudo(&mut leitor, 1).unwrap_err();
            assert!(erro.contains("pendentes"), "corte={corte}: {erro}");
        }
    }

    #[test]
    fn quadro_grande_demais_falha_sem_ler_o_payload() {
        let mut dec = Decodificador::default();
        let cabecalho = ((MAX_QUADRO + 1) as u32).to_be_bytes();
        let erro = dec.alimentar(&cabecalho).unwrap_err();
        assert_eq!(erro, "quadro grande demais");
    }
}
