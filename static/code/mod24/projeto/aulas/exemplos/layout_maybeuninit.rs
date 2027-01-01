//! Layout de structs, padding, `MaybeUninit` e `ManuallyDrop`.
#![deny(unsafe_op_in_unsafe_fn)]

use std::mem::{self, ManuallyDrop, MaybeUninit, offset_of};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Layout fixo para atravessar FFI ou gravar em disco.
#[repr(C)]
struct Cabecalho {
    magia: u16,
    tipo: u8,
    flags: u8,
    lsn: u64,
    tamanho: u32,
}

/// Sem `repr(C)` o compilador pode reordenar os campos.
#[allow(dead_code)]
#[repr(Rust)]
struct Reordenado {
    primeiro: u8,
    segundo: u64,
    terceiro: u16,
}

static DROPS: AtomicUsize = AtomicUsize::new(0);

struct Rastreador(&'static str);

impl Drop for Rastreador {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::SeqCst);
        println!("drop de {}", self.0);
    }
}

/// Preenche um array dentro de `MaybeUninit` sem criar um valor intermediário
/// inválido.
fn montar_array() -> [u32; 4] {
    let mut saida: MaybeUninit<[u32; 4]> = MaybeUninit::uninit();
    let inicio = saida.as_mut_ptr().cast::<u32>();
    for (indice, valor) in [10u32, 20, 30, 40].into_iter().enumerate() {
        // SAFETY: `MaybeUninit<[u32; 4]>` tem espaço e alinhamento para 4 u32;
        // o índice vai de 0 a 3, então cada escrita fica dentro do buffer.
        unsafe {
            inicio.add(indice).write(valor);
        }
    }
    // SAFETY: as quatro posições foram inicializadas no laço acima.
    unsafe { saida.assume_init() }
}

/// Libera um valor guardado em `ManuallyDrop` exatamente uma vez.
fn liberar_uma_vez() {
    DROPS.store(0, Ordering::SeqCst);
    let mut item = ManuallyDrop::new(Rastreador("manual"));
    println!("antes do drop_in_place: drops={}", DROPS.load(Ordering::SeqCst));
    // SAFETY: `item` é válido e ainda não foi liberado; não tocamos nele
    // depois desta chamada.
    unsafe {
        ManuallyDrop::drop(&mut item);
    }
    println!("depois do drop_in_place: drops={}", DROPS.load(Ordering::SeqCst));
}

fn main() {
    println!(
        "Cabecalho: size={} align={}",
        mem::size_of::<Cabecalho>(),
        mem::align_of::<Cabecalho>(),
    );
    println!(
        "offsets: magia={} tipo={} flags={} lsn={} tamanho={}",
        offset_of!(Cabecalho, magia),
        offset_of!(Cabecalho, tipo),
        offset_of!(Cabecalho, flags),
        offset_of!(Cabecalho, lsn),
        offset_of!(Cabecalho, tamanho),
    );
    let uteis = mem::size_of::<u16>()
        + mem::size_of::<u8>()
        + mem::size_of::<u8>()
        + mem::size_of::<u64>()
        + mem::size_of::<u32>();
    let padding = mem::size_of::<Cabecalho>() - uteis;
    println!("bytes úteis={uteis} padding={padding}");

    println!(
        "Reordenado: size={} align={}",
        mem::size_of::<Reordenado>(),
        mem::align_of::<Reordenado>(),
    );

    let array = montar_array();
    println!("array via MaybeUninit: {array:?}");

    liberar_uma_vez();
    println!("drops totais: {}", DROPS.load(Ordering::SeqCst));
}
