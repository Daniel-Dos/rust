//! Escrita parcial, fila limitada e half-close simulados.
//!
//! O "socket" daqui aceita no máximo 3 bytes por write e tem fila de 2
//! quadros. É pequeno de propósito: mostra o que o servidor precisa fazer
//! quando o cliente lê devagar e quando um lado fecha a escrita.

use std::collections::VecDeque;

const MAX_QUADRO: usize = 32;
const BYTES_POR_WRITE: usize = 3;

fn codificar(payload: &[u8]) -> Vec<u8> {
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

struct Escritor {
    fila: VecDeque<Vec<u8>>,
    capacidade: usize,
    fechado_escrita: bool,
}

impl Escritor {
    fn novo(capacidade: usize) -> Self {
        Self { fila: VecDeque::new(), capacidade, fechado_escrita: false }
    }

    // Não espera: quem chama decide se para de ler ou responde erro.
    fn enfileirar(&mut self, bytes: Vec<u8>) -> Result<(), &'static str> {
        if self.fechado_escrita {
            return Err("escrita ja encerrada");
        }
        if self.fila.len() >= self.capacidade {
            return Err("fila cheia: pare de ler ate esvaziar");
        }
        self.fila.push_back(bytes);
        Ok(())
    }

    // Simula um write que só aceita BYTES_POR_WRITE por vez.
    fn escrever_um_pedaco(&mut self) -> usize {
        let Some(mut da_vez) = self.fila.pop_front() else {
            return 0;
        };
        let escrito = da_vez.len().min(BYTES_POR_WRITE);
        let resto = da_vez.split_off(escrito);
        if !resto.is_empty() {
            self.fila.push_front(resto);
        }
        escrito
    }

    fn encerrar_escrita(&mut self) {
        self.fechado_escrita = true;
    }
}

fn main() {
    let mut escritor = Escritor::novo(2);
    let q1 = codificar(b"ok sku-1");
    let q2 = codificar(b"ok sku-2");
    let q3 = codificar(b"erro: fila cheia");

    println!("enfileira 1: {:?}", escritor.enfileirar(q1));
    println!("enfileira 2: {:?}", escritor.enfileirar(q2));
    println!("enfileira 3: {:?}", escritor.enfileirar(q3));

    let mut writes = 0;
    let mut total = 0;
    loop {
        let n = escritor.escrever_um_pedaco();
        if n == 0 {
            break;
        }
        writes += 1;
        total += n;
    }
    println!("dois quadros em {writes} writes, {total} bytes, fila vazia: {}", escritor.fila.is_empty());

    // Half-close: depois de shutdown(Write), não se enfileira mais nada,
    // mas a leitura (e as respostas já enfileiradas) continuam valendo.
    let resposta = codificar(b"ok");
    let total_resposta = resposta.len();
    escritor.enfileirar(resposta).unwrap();
    escritor.encerrar_escrita();
    println!("enfileirar apos half-close: {:?}", escritor.enfileirar(codificar(b"outro")));
    println!(
        "resposta ja na fila ainda sai (parcial): {} de {total_resposta} bytes",
        escritor.escrever_um_pedaco()
    );

    // Ao ler EOF: quadro pela metade é truncamento; buffer vazio é fim normal.
    let inteiro = codificar(b"GET sku-1");
    let mut limpo = Decodificador::default();
    let recebidos = limpo.alimentar(&inteiro).unwrap();
    println!("EOF limpo: {} quadro(s), pendentes={}, resultado={:?}",
        recebidos.len(), limpo.buf.len(),
        if limpo.buf.is_empty() { "fim normal" } else { "truncado" });

    let mut truncado = Decodificador::default();
    let parte = &inteiro[..inteiro.len() - 2];
    let _ = truncado.alimentar(parte).unwrap();
    println!("EOF no meio do quadro: pendentes={}, resultado={:?}",
        truncado.buf.len(),
        if truncado.buf.is_empty() { "fim normal" } else { "truncado" });
}
