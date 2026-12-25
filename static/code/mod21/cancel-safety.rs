//! Cancel-safety: os bytes parciais moram no `Leitor`, não no future. Se o
//! future for dropado no meio da linha, o progresso não se perde e uma nova
//! tentativa continua de onde parou.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Fonte {
    bytes: &'static [u8],
    posicao: usize,
}

impl Fonte {
    fn proximo(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.posicao)?;
        self.posicao += 1;
        Some(byte)
    }
}

struct Leitor {
    buffer: String,
}

struct LerLinha<'a> {
    fonte: &'a mut Fonte,
    leitor: &'a mut Leitor,
}

impl Future for LerLinha<'_> {
    type Output = Option<String>;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<String>> {
        let this = self.get_mut();
        for _ in 0..2 {
            let Some(byte) = this.fonte.proximo() else {
                return Poll::Ready(None);
            };
            if byte == b'\n' {
                let linha = this.leitor.buffer.clone();
                this.leitor.buffer.clear();
                return Poll::Ready(Some(linha));
            }
            this.leitor.buffer.push(char::from(byte));
        }
        Poll::Pending
    }
}

fn main() {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);

    let mut fonte = Fonte {
        bytes: b"abc\ndef",
        posicao: 0,
    };
    let mut leitor = Leitor {
        buffer: String::new(),
    };

    {
        let mut futuro = Box::pin(LerLinha {
            fonte: &mut fonte,
            leitor: &mut leitor,
        });
        assert!(futuro.as_mut().poll(&mut cx).is_pending());
        println!("futuro cancelado no meio da linha");
    }
    println!(
        "parcial preservado={:?} posicao={}",
        leitor.buffer, fonte.posicao
    );

    let mut futuro = Box::pin(LerLinha {
        fonte: &mut fonte,
        leitor: &mut leitor,
    });
    match futuro.as_mut().poll(&mut cx) {
        Poll::Ready(Some(linha)) => println!("linha={linha}"),
        outra => println!("inesperado: {outra:?}"),
    }
}
