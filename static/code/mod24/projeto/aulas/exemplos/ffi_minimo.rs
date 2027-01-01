//! Primeira chamada FFI: funções C simples e strings terminadas em NUL.
//!
//! O exemplo usa apenas a biblioteca padrão e funções da libc do sistema.
//! Rode com `rustc --edition 2024 ffi_minimo.rs -o /tmp/ffi_minimo`.

use std::ffi::{CStr, CString, c_char, c_int};

// Declaração de símbolos que serão resolvidos pelo linker. O compilador Rust
// não lê o cabeçalho `.h`: a assinatura precisa bater com o código C.
unsafe extern "C" {
    fn abs(valor: c_int) -> c_int;
    fn strlen(texto: *const c_char) -> usize;
}

fn main() {
    // `abs` recebe e devolve um inteiro comum: nenhum ponteiro, nenhuma
    // alocação. Ainda assim é `unsafe`, porque a ABI não é verificada.
    // SAFETY: `abs` aceita qualquer `c_int` e não guarda estado.
    let absoluto = unsafe { abs(-42) };
    println!("abs(-42) = {absoluto}");
    assert_eq!(absoluto, 42);

    // Uma string C não é `&str`: é uma sequência de bytes terminada em NUL.
    // `CString` é dona do buffer, copia o texto e garante o terminador.
    let texto = CString::new("armazem").expect("texto sem NUL interno");
    // SAFETY: `texto` vive até o fim do bloco e `as_ptr()` devolve um
    // ponteiro válido para bytes terminados em NUL; `strlen` só lê até o NUL.
    let tamanho = unsafe { strlen(texto.as_ptr()) };
    println!("strlen(\"armazem\") = {tamanho}");
    assert_eq!(tamanho, 7);

    // NUL no meio quebraria o contrato de string C; `CString::new` recusa.
    let nulo_interno = CString::new("a\0b");
    println!("CString com NUL interno rejeitada: {}", nulo_interno.is_err());
    assert!(nulo_interno.is_err());

    // `CStr` empresta o buffer de um ponteiro vindo de C, sem assumir posse.
    // SAFETY: o ponteiro de `texto` continua válido enquanto `texto` vive.
    let emprestada = unsafe { CStr::from_ptr(texto.as_ptr()) };
    println!(
        "CStr emprestada: {:?} (bytes={:?})",
        emprestada.to_str().expect("UTF-8"),
        emprestada.to_bytes()
    );
    assert_eq!(emprestada.to_bytes(), b"armazem");
}
