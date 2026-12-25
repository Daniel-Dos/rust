---
sidebar_position: 0
sidebar_label: Módulos, crates e Cargo
---

<div className="row">
<div className="col">

# Módulos, crates e Cargo

Até aqui o curso caberia em um arquivo por exercício. Projeto real não cabe: o
CRUD dos módulos anteriores já tem tipos, regras de negócio, entrada e saída
misturados. Neste módulo você aprende a separar responsabilidades com `mod`,
distribuir o código entre biblioteca e binário, controlar dependências e
features, montar um workspace e preparar o pacote para publicação.

O fio condutor é o **CRUD dos Módulos 02 a 07**. Ele deixa de ser um `main.rs`
grande e vira um workspace com uma biblioteca testável, um binário fino e
dependências declaradas de forma explícita.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod08`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod08)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- organizar código em módulos com `pub`, `pub(crate)` e `pub(super)`;
- navegar pela árvore com `crate::`, `super::`, `self::` e reexportar com
  `pub use`;
- separar biblioteca (`lib.rs`) e binário (`main.rs`), inclusive com
  `src/bin/`;
- declarar dependências e entender o versionamento semver do `Cargo.toml`;
- usar features e `#[cfg]` para compilar código opcional;
- montar um workspace com `resolver = "3"` e dependências compartilhadas;
- documentar, empacotar e publicar um crate com `cargo doc`, `cargo package` e
  `cargo publish`;
- diferenciar publicar uma biblioteca de distribuir um binário.

## Aulas

1. [Módulos e visibilidade](./1-modulos-visibilidade.md): `mod`, `pub`,
   `pub(crate)`, `pub(super)`, paths, `use` e reexportação.
2. [Crates de biblioteca e binário](./2-crates-lib-bin.md): `lib.rs`,
   `main.rs`, `src/bin/` e separação de responsabilidades.
3. [`Cargo.toml` e dependências](./3-cargo-toml-dependencias.md): semver, path,
   git, `dev-dependencies` e `Cargo.lock`.
4. [Features e `cfg`](./4-features-cfg.md): código opcional, `default`,
   `dep:` e unificação de features.
5. [Workspaces](./5-workspaces.md): `members`, `resolver = "3"` e
   dependências compartilhadas.
6. [Publicação e tooling](./6-publicacao-tooling.md): metadados, rustdoc,
   `cargo package`, `cargo publish` e MSRV.
7. [Laboratório](./7-laboratorio.md) (opcional): reorganizar o CRUD em
   workspace.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você reorganiza o CRUD em um workspace com `crud-core` (biblioteca) e
`crud-cli` (binário), e opcionalmente adiciona `crud-store` atrás de uma
feature. O objetivo não é escrever novas regras de negócio, e sim distribuir o
que já existe em camadas com visibilidade e dependências corretas.

## Pré-requisitos

Este módulo assume os
[Módulos 02](../rust-module-2/index.md),
[03](../rust-module-3/index.md),
[04](../rust-module-4/index.md),
[05](../rust-module-5/index.md),
[06](../rust-module-6/index.md) e
[07](../rust-module-7/index.md):

- structs, enums, `Vec` e `HashMap`;
- métodos, `impl` e pattern matching;
- ownership, empréstimos e slices;
- traits e `impl Trait`;
- `Result`, `Option` e o operador `?`;
- closures e iteradores.

## O que vem depois

No [Módulo 09](../rust-module-9/index.md) o foco passa para **testes e
qualidade**. A biblioteca que você separa aqui é exatamente o que será coberto
por testes unitários, de integração e doc tests.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
