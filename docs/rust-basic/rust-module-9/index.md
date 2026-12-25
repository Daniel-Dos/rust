---
sidebar_position: 0
sidebar_label: Testes e qualidade
---

<div className="row">
<div className="col">

# Testes e qualidade de código

Rust coloca testes na linguagem: `#[test]`, `cargo test`, doc tests e um
harness integrado. Mas testar é só metade da qualidade. `clippy`, `rustfmt` e
cobertura fecham o ciclo e transformam "funciona na minha máquina" em algo que
o CI consegue verificar.

Neste módulo você testa a biblioteca `crud-core` que separou no Módulo 08, do
teste unitário ao pipeline de integração contínua.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod09`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod09)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever testes unitários com `#[cfg(test)]`, `assert!`, `assert_eq!` e
  `assert_ne!`;
- testar funções privadas;
- criar testes de integração na pasta `tests/`, com `common/mod.rs`;
- usar `#[ignore]`, `--ignored`, `--nocapture` e `--test-threads=1`;
- escrever doc tests com `no_run`, `should_panic`, `compile_fail` e `text`;
- montar fixtures, builders e testes orientados a tabela;
- usar `Result` no retorno de testes e fakes no lugar de mocks;
- configurar `clippy` e `rustfmt`, inclusive no CI;
- medir cobertura com `cargo llvm-cov` e entender seus limites.

## Aulas

1. [Testes unitários](./1-testes-unitarios.md): o módulo `tests`, asserções e
   código privado.
2. [Testes de integração](./2-testes-integracao.md): pasta `tests/`, API
   pública e opções do `cargo test`.
3. [Doc tests](./3-doc-tests.md): exemplos na documentação como contrato.
4. [Fixtures e padrões](./4-fixtures-e-padroes.md): builders, tabelas, `Result`
   e fakes.
5. [`clippy` e `rustfmt`](./5-clippy-rustfmt.md): lints e formatação.
6. [Cobertura e CI](./6-cobertura-ci.md): `cargo llvm-cov` e GitHub Actions.
7. [Laboratório](./7-laboratorio.md) (opcional): testes no CRUD.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você adiciona testes unitários, de integração e doc tests ao workspace do
Módulo 08. O foco é testar comportamento, não repetir a implementação.

## Pré-requisitos

Este módulo assume os
[Módulos 06](../rust-module-6/index.md),
[08](../rust-module-8/index.md) e a sintaxe de módulos:

- `Result`, `Option` e o operador `?`;
- biblioteca, binário e `Cargo.toml`;
- módulos, `pub` e `use`;
- `Vec`, iteradores e closures.

## O que vem depois

No [Módulo 10](../rust-module-10/index.md) o foco passa para **web, async e
deploy**. Os testes e o pipeline de CI que você monta aqui continuam valendo
para o serviço HTTP.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
