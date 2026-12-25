//! `Pin` em dois casos: `Unpin` permite `Pin::new`; `!Unpin` exige `Box::pin`
//! ou `pin!` para garantir que o valor não será movido.

use std::marker::PhantomPinned;
use std::pin::Pin;

#[derive(Debug)]
struct AutoReferencial {
    valor: u32,
    _pin: PhantomPinned,
}

impl AutoReferencial {
    fn novo(valor: u32) -> Self {
        Self {
            valor,
            _pin: PhantomPinned,
        }
    }

    fn valor(self: Pin<&Self>) -> u32 {
        self.valor
    }
}

fn main() {
    let mut numero = 10_u32;
    let mut pin_numero = Pin::new(&mut numero);
    *pin_numero = 11;
    println!("numero={numero}");

    let fixo = Box::pin(AutoReferencial::novo(7));
    println!("fixo={}", fixo.as_ref().valor());

    let mut futuro = std::pin::pin!(async { 20 + 22 });
    let _: Pin<&mut _> = futuro.as_mut();
    println!("futuro fixado no stack");
}
