//! Abstração segura com `unsafe` interno: uma célula de uso único que troca
//! um valor entre threads sem lock.
#![deny(unsafe_op_in_unsafe_fn)]

use std::cell::UnsafeCell;
use std::hint::spin_loop;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread;

const VAZIO: u8 = 0;
const ESCREVENDO: u8 = 1;
const CHEIO: u8 = 2;
const CONSUMIDO: u8 = 3;

/// Célula que aceita um único valor e permite que outra thread o retire.
///
/// O contrato público é: `guardar` entrega o valor no máximo uma vez e
/// `tomar` devolve o valor no máximo uma vez. Quem chama nunca usa `unsafe`.
pub struct CelulaUnica<T> {
    estado: AtomicU8,
    valor: UnsafeCell<MaybeUninit<T>>,
}

// SAFETY: `T: Send` permite mover o valor guardado para outra thread. A troca
// de estado por CAS garante que só uma thread escreve e só uma lê o valor.
unsafe impl<T: Send> Send for CelulaUnica<T> {}
unsafe impl<T: Send> Sync for CelulaUnica<T> {}

impl<T> CelulaUnica<T> {
    #[must_use]
    pub fn nova() -> Self {
        Self {
            estado: AtomicU8::new(VAZIO),
            valor: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    /// Guarda `valor` se a célula nunca tiver sido usada.
    ///
    /// # Errors
    ///
    /// Devolve o próprio valor quando a célula já foi preenchida ou consumida.
    pub fn guardar(&self, valor: T) -> Result<(), T> {
        if self
            .estado
            .compare_exchange(VAZIO, ESCREVENDO, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return Err(valor);
        }
        // SAFETY: o CAS ganhou o estado ESCREVENDO, então nenhuma outra thread
        // lê ou escreve o slot até a publicação em CHEIO.
        unsafe {
            (*self.valor.get()).write(valor);
        }
        self.estado.store(CHEIO, Ordering::Release);
        Ok(())
    }

    /// Retira o valor se ele já tiver sido publicado e ainda não consumido.
    pub fn tomar(&self) -> Option<T> {
        if self
            .estado
            .compare_exchange(CHEIO, CONSUMIDO, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return None;
        }
        // SAFETY: só a thread que venceu o CAS de CHEIO para CONSUMIDO lê o
        // slot; o Acquire enxerga a escrita publicada com Release em `guardar`.
        Some(unsafe { (*self.valor.get()).assume_init_read() })
    }
}

impl<T> Drop for CelulaUnica<T> {
    fn drop(&mut self) {
        if *self.estado.get_mut() == CHEIO {
            // SAFETY: `&mut self` garante acesso exclusivo; CHEIO significa que
            // o valor foi inicializado e ainda não foi consumido.
            unsafe {
                self.valor.get_mut().assume_init_drop();
            }
        }
    }
}

fn main() {
    let celula = Arc::new(CelulaUnica::nova());
    let produtor = {
        let celula = Arc::clone(&celula);
        thread::spawn(move || {
            let resultado = celula.guardar(String::from("ola de outra thread"));
            assert!(resultado.is_ok());
            // Segunda escrita é rejeitada e devolve o valor sem tocar no slot.
            assert!(celula.guardar(String::from("tarde demais")).is_err());
        })
    };

    let mut recebido = None;
    while recebido.is_none() {
        recebido = celula.tomar();
        if recebido.is_none() {
            spin_loop();
        }
    }
    produtor.join().expect("produtor");
    println!("recebido: {:?}", recebido.expect("valor"));
    println!("segunda leitura: {:?}", celula.tomar());
}
