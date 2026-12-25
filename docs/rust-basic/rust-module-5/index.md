---
sidebar_position: 0
sidebar_label: Traits e generics
---

<div className="row">
<div className="col">

# Traits e generics

No Módulo 04 você aprendeu a entregar e emprestar valores. Agora o foco é
**generalizar comportamento**: escrever uma função que serve para vários tipos
e um contrato que vários tipos podem cumprir, sem repetir código e sem perder
performance.

Generics permitem parametrizar o tipo (`fn maior<T>`); traits descrevem o que um
tipo sabe fazer (`trait Resumo`); trait bounds amarram as duas ideias
(`T: Resumo`). No fim, você escolhe entre **dispatch estático**, resolvido em
tempo de compilação, e **dispatch dinâmico**, resolvido em tempo de execução com
um ponteiro de vtable.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod05`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod05)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever funções, structs e enums genéricos e explicar a monomorphization;
- definir traits com métodos obrigatórios e métodos default;
- exigir comportamento com trait bounds, `where` e `impl Trait`;
- implementar `Display`, `Debug`, `Clone`, `PartialEq`, `Default` e `From`;
- explicar a orphan rule e quando ela impede uma implementação;
- usar `&dyn` e `Box<dyn>` para coleções heterogêneas;
- reconhecer os limites de dyn compatibility;
- escolher entre generics, `dyn`, enum e associated types com critério.

## Aulas

1. [Generics](./1-generics.md): funções, structs, enums, `impl<T>` e
   monomorphization.
2. [Traits](./2-traits.md): contrato, implementação, métodos default e `Self`.
3. [Trait bounds e impl Trait](./3-trait-bounds.md): `T: A + B`, `where` e as
   duas posições de `impl Trait`.
4. [Traits da biblioteca padrão](./4-traits-std.md): `Display`, `Debug`,
   `Clone`, `PartialEq`, `Default`, `From`/`Into` e a orphan rule.
5. [Trait objects](./5-trait-objects.md): `&dyn`, `Box<dyn>`, dispatch
   dinâmico e dyn compatibility.
6. [Arquitetura: generics, dyn e associated types](./6-arquitetura-traits.md):
   associated types, supertraits e a decisão entre estático e dinâmico.
7. [Laboratório](./7-laboratorio.md) (opcional): repositório genérico com
   traits, bounds e trait objects.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você transforma o CRUD em um repositório genérico. Começa extraindo os traits
`Identificavel` e `Resumo`, implementa `RepositorioMemoria<T>`, adiciona métodos
default, usa `&dyn Repositorio<Item = Produto>` e fecha com uma função genérica
e um relatório heterogêneo de `Box<dyn Resumo>`.

## Pré-requisitos

Este módulo assume os
[Módulos 02](../rust-module-2/index.md),
[03](../rust-module-3/index.md) e
[04](../rust-module-4/index.md):

- structs, enums, `Vec<T>` e `Option<T>`;
- métodos com `&self`, `&mut self` e `self`;
- ownership, referências e lifetimes;
- `derive` e a diferença entre mover e emprestar.

Você **não** precisa dominar `Result` nem iteradores: esses assuntos ficam para
os Módulos 06 e 07. As soluções de referência do laboratório usam adaptadores de
iterador e `?` em `Option`; se ainda não os viu, resolva com `for` e `match` e
compare depois.

## O que vem depois

No [Módulo 06](../rust-module-6/index.md) o foco passa para **tratamento de
erros**: `Result`, o operador `?`, erros customizados e logging. O `From` que
você aprende aqui é o que permite converter erros automaticamente com `?`.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
