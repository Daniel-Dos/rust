//! FFI com C usando só a biblioteca padrão e funções da libc do sistema.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

unsafe extern "C" {
    fn strlen(texto: *const c_char) -> usize;
    fn abs(valor: c_int) -> c_int;
    fn qsort(
        base: *mut c_void,
        quantidade: usize,
        tamanho: usize,
        comparar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>,
    );
}

/// Comparador chamado pelo `qsort`. O `catch_unwind` fica dentro do limite
/// `extern "C"`: um pânico não pode atravessar essa fronteira.
extern "C" fn comparar_i32(a: *const c_void, b: *const c_void) -> c_int {
    let resultado = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: o `qsort` passa ponteiros para elementos `i32` vivos do
        // vetor durante a chamada, com alinhamento de `i32`.
        let (a, b) = unsafe { (ptr::read(a.cast::<i32>()), ptr::read(b.cast::<i32>())) };
        a.cmp(&b) as c_int
    }));
    resultado.unwrap_or(0)
}

/// Callback chamado por suposto código C: o pânico é contido aqui e vira um
/// código de erro, nunca um unwind através da ABI C.
extern "C" fn callback_protegido(valor: c_int) -> c_int {
    match catch_unwind(AssertUnwindSafe(|| {
        if valor < 0 {
            panic!("valor negativo não é aceito");
        }
        valor * 2
    })) {
        Ok(resultado) => resultado,
        Err(_) => -1,
    }
}

fn main() {
    // `CString` é dono do buffer e garante o terminador NUL.
    let texto = CString::new("armazem").expect("texto sem NUL interno");
    // SAFETY: `as_ptr` aponta para bytes válidos terminados em NUL enquanto
    // `texto` vive nesta linha; `strlen` só lê até o terminador.
    let tamanho = unsafe { strlen(texto.as_ptr()) };
    println!("strlen(\"armazem\") = {tamanho}");
    assert_eq!(tamanho, 7);

    // SAFETY: `abs` aceita qualquer `c_int`, sem ponteiros.
    let absoluto = unsafe { abs(-42) };
    println!("abs(-42) = {absoluto}");

    let nulo_interno = CString::new("a\0b");
    println!("CString com NUL interno rejeitada: {}", nulo_interno.is_err());

    let mut numeros = vec![3, 1, 2];
    let quantidade = numeros.len();
    // SAFETY: o vetor é mutável, tem `quantidade` elementos de
    // `size_of::<i32>()` bytes cada, e o comparador devolve uma ordem total
    // para `i32`. O vetor não é realocado durante a chamada.
    unsafe {
        qsort(
            numeros.as_mut_ptr().cast::<c_void>(),
            quantidade,
            mem::size_of::<i32>(),
            Some(comparar_i32),
        );
    }
    println!("ordenado = {numeros:?}");
    assert_eq!(numeros, [1, 2, 3]);

    // Pânico dentro do callback é capturado antes de voltar para C.
    let _hook_anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let contido = callback_protegido(-1);
    let normal = callback_protegido(21);
    let _ = std::panic::take_hook();
    println!("callback(-1) = {contido} (pânico contido no limite C)");
    println!("callback(21) = {normal}");
    assert_eq!(contido, -1);
    assert_eq!(normal, 42);

    // `CStr` empresta os bytes de um ponteiro vindo de C sem assumir posse.
    // SAFETY: o ponteiro de `texto` é válido e terminado em NUL.
    let emprestado = unsafe { CStr::from_ptr(texto.as_ptr()) };
    println!("CStr emprestada: {:?}", emprestado.to_str().expect("UTF-8"));
}
