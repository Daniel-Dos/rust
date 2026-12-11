// src/lib.rs (crate `calculadora`)
// Doc tests são exemplos na documentação, compilados e executados por
// `cargo test --doc`.

/// Soma dois inteiros.
///
/// ```
/// use calculadora::somar;
///
/// assert_eq!(somar(2, 3), 5);
/// ```
pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}

/// Divide `a` por `b`.
///
/// O exemplo não roda, mas precisa compilar.
///
/// ```no_run
/// use calculadora::dividir;
///
/// let resultado = dividir(10, 2).unwrap();
/// println!("{resultado}");
/// ```
///
/// Divisão por zero entra em pânico.
///
/// ```should_panic
/// use calculadora::dividir;
///
/// dividir(1, 0).unwrap();
/// ```
///
/// O `Result` precisa ser tratado: não há conversão implícita para `i32`.
///
/// ```compile_fail
/// use calculadora::dividir;
///
/// let _: i32 = dividir(1, 2);
/// ```
pub fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        panic!("divisão por zero");
    }
    Ok(a / b)
}

/// Este bloco é apenas ilustrativo, não é compilado.
///
/// ```text
/// entrada -> validar -> calcular -> saída
/// ```
pub fn pipeline() {}
