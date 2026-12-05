---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

## Módulo 01 – Introdução e fundamentos da linguagem

- História e propósito do Rust
- Instalação com `rustup`, `cargo` e o primeiro projeto
- Estrutura básica de um programa
- Variáveis, mutabilidade e constantes
- Tipos primitivos e operadores

### 📌 Laboratório

Hello world, manipulação de variáveis e tipos com `cargo run`.

---

## Módulo 02 – Controle de fluxo e tipos compostos

- `if`/`else` e `match`
- `loop`, `while` e `for`
- Tuplas e arrays
- `Vec` e `HashMap`
- Structs e enums

### 📌 Laboratório

Implementar um CRUD (Create, Read, Update e Delete) em memória usando `Vec` e
`HashMap`.

---

## Módulo 03 – Funções, structs e enums

- Funções e múltiplos retornos
- Métodos com `impl`
- Enums e `Option`
- Pattern matching
- Boas práticas e design idiomático

### 📌 Laboratório

Refatorar o CRUD usando `struct` e `enum`.

---

## Módulo 04 – Ownership, borrowing e lifetimes

- O modelo de memória do Rust
- Ownership e `move`
- Borrowing e referências
- Slices
- Lifetimes

### 📌 Laboratório

Exercícios de empréstimo, referências e slices.

---

## Módulo 05 – Traits e generics

- Traits
- Implementações padrão
- Generics
- Trait bounds
- Trait objects (`dyn`)

### 📌 Laboratório

Criar um repositório genérico com traits.

---

## Módulo 06 – Tratamento de erros

- `panic!` e `Result`
- O operador `?`
- Erros customizados
- `thiserror` e `anyhow`
- Logging com `log` e `tracing`

### 📌 Laboratório

Criar funções com tratamento de erros e logging estruturado.

---

## Módulo 07 – Coleções e iteradores

- `Vec`, `HashMap`, `HashSet` e `BTreeMap`
- Closures
- Iteradores e adaptadores
- `collect` e consumo de iteradores

### 📌 Laboratório

Construir um pipeline de processamento de dados com `Iterator`.

---

## Módulo 08 – Módulos, crates e Cargo

- `mod` e visibilidade com `pub`
- Organização de projetos (`bin` e `lib`)
- `Cargo.toml`, features e workspaces
- Gerenciamento de dependências

### 📌 Laboratório

Organizar o projeto CRUD em múltiplos módulos e um workspace.

---

## Módulo 09 – Testes e qualidade de código

- Testes unitários
- Testes de integração
- Doc tests
- `clippy` e `rustfmt`
- Cobertura de código

### 📌 Laboratório

Criar testes unitários e de integração para o CRUD.

---

## Módulo 10 – Web, async e deploy

- HTTP com `axum`
- JSON, status codes e validação
- `async`/`await` com `tokio`
- Banco de dados com `sqlx`
- Docker, `tracing` e observabilidade

### 📌 Laboratório

Containerizar o serviço e expor métricas, traces e logs.
