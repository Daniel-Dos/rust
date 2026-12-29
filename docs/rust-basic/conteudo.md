---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

## Módulo 01: Introdução e fundamentos da linguagem Rust

- História e propósito do Rust
- Características da linguagem
- Instalação com `rustup`, `cargo` e o primeiro projeto
- Estrutura básica de um programa
- Variáveis, mutabilidade, shadowing e constantes
- Tipos primitivos, tuplas e arrays
- Operadores

### 📌 Laboratório

Hello world, manipulação de variáveis, tipos, tuplas e arrays com `cargo run`.

---

## Módulo 02: Controle de fluxo, coleções e modelagem de dados

- `if` como expressão, `loop`, `while` e `for`
- Vetores (`Vec<T>`)
- Mapas (`HashMap`)
- Structs, métodos e organização de dados
- Enums, `Option<T>`, `match` e `if let`

### 📌 Laboratório

CRUD de produtos em memória com `Vec` e `HashMap`, incluindo estoque e
`enum Status`.

---

## Módulo 03: Funções, métodos e pattern matching

- Funções com parâmetros tipados, retorno, statements e expressões
- Escopo, ordem de declaração e retorno antecipado
- Métodos, funções associadas, `Self` e múltiplos blocos `impl`
- Os três receptores: `self`, `&self` e `&mut self`
- Pattern matching com destructuring, `|`, faixas `..=`, `_`, `..`, guards e `@`
- `if let` com `else`, `while let` e `let else`
- Design idiomático com tipos: enums, newtypes e validação no construtor

### 📌 Laboratório

Refatorar o CRUD em funções e métodos, validando entradas com `match` e
`let else`.

---

## Módulo 04: Ownership, borrowing e lifetimes

- O modelo de memória: stack, heap e a representação de `String`
- Ownership, `move`, `Copy`, `clone` e `drop`
- Borrowing, NLL e as regras que o borrow checker aplica
- Slices: `&str`, `&[T]` e APIs que aceitam empréstimo
- Lifetimes: anotação, elision e o borrow checker na prática
- Lifetimes em structs e métodos, `'static` e pegadinhas da edition 2024

### 📌 Laboratório

Exercícios de empréstimo, referências e slices sobre o CRUD, com um struct que
guarda referência.

---

## Módulo 05: Traits e generics

- Generics em funções, structs e enums, com monomorphization
- Traits: contratos, métodos default e implementação
- Trait bounds, `where` e `impl Trait`
- Traits da biblioteca padrão e a orphan rule
- Trait objects, dispatch dinâmico e dyn compatibility
- Associated types, supertraits e quando escolher generics ou `dyn`

### 📌 Laboratório

Criar um repositório genérico com traits, com dispatch estático e trait objects,
mais um relatório heterogêneo.

---

## Módulo 06: Tratamento de erros

- `panic!`, `Result` e `Option`: quando abortar e quando retornar
- O operador `?`, `From` e propagação de erros
- Erros customizados com `Display`, `Error` e `source`
- `thiserror` em bibliotecas e `anyhow` em aplicações
- Logging estruturado com `log` e `tracing`
- Erros em APIs: `Box<dyn Error>`, erro opaco e fronteiras de camada

### 📌 Laboratório

CRUD falível com erros tipados, contexto e logging estruturado.

---

## Módulo 07: Coleções e iteradores

- `Vec` e slices: operações avançadas
- `HashMap`, `HashSet`, `BTreeMap` e `BTreeSet`: escolha e operações
- Closures, captura e `move`
- `Iterator`, adaptadores e laziness
- Consumo com `collect`, `fold`, `sum` e `partition`
- Iteradores customizados, `impl Iterator` e `IntoIterator`

### 📌 Laboratório

Pipeline de pedidos com coleções, closures e iteradores.

---

## Módulo 08: Módulos, crates e Cargo

- `mod` e visibilidade com `pub`, `pub(crate)` e `pub(super)`
- Paths (`crate::`, `super::`, `self::`), `use` e `pub use`
- Organização de projetos (`bin` e `lib`, `src/bin/`)
- `Cargo.toml`, dependências e `Cargo.lock`
- Features e `#[cfg]`
- Workspaces e `resolver = "3"`
- Publicação, rustdoc e MSRV

### 📌 Laboratório

Organizar o projeto CRUD em múltiplos módulos e um workspace.

---

## Módulo 09: Testes e qualidade de código

- Testes unitários
- Testes de integração
- Doc tests
- Fixtures, builders e testes orientados a tabela
- `clippy` e `rustfmt`
- Cobertura de código e CI

### 📌 Laboratório

Criar testes unitários e de integração para o CRUD.

---

## Módulo 10: Web, async e deploy

- `async`/`await` e Tokio: Future lazy, runtime, `spawn`, `join!`, `select!`,
  `timeout` e `spawn_blocking`
- `Send` entre `await`s e o que não pode atravessar um ponto de suspensão
- HTTP com `axum`: Router, handlers, `State`, extractors, fallback e middleware
- JSON com `serde`, validação no domínio e status codes
- Erros HTTP com `IntoResponse` e Problem Details (RFC 9457)
- Banco de dados com `sqlx`: pool, migrations com `sqlx-cli`, queries em
  runtime, `FromRow`, transações e `RETURNING`
- Mapeamento de `sqlx::Error` para 404, 409, 503 e 500
- Observabilidade com `tracing`, logs JSON, request id, métricas Prometheus e
  health checks
- Docker multi-stage, imagem non-root, compose com Postgres e CI para GHCR

### 📌 Laboratório

Construir a API `catalogo-api` com workspace, CRUD em `axum`, SQLite com
migrations, observabilidade e imagem Docker.

---

## Desafio final (opcional)

Projeto de uma API de biblioteca com autores, livros e empréstimos, em workspace
com `axum`, `sqlx` e SQLite. Cobre modelagem, transações, concorrência,
observabilidade, Docker e CI, com milestones e rubrica. Não é exigido para o
certificado. [Ver o desafio final](./objetivo.md).
