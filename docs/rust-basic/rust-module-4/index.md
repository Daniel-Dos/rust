---
sidebar_position: 0
sidebar_label: Ownership, borrowing e lifetimes
---

<div className="row">
<div className="col">

# Ownership, borrowing e lifetimes

Este é o módulo que explica por que Rust não precisa de coletor de lixo e, ao
mesmo tempo, não exige `free` manual. Você já vinha usando referências, `&self`
e `&mut self` como atalho; agora as regras por trás delas ficam explícitas.

A ideia central é simples: cada valor tem **um dono**, e o compilador sabe
exatamente quando esse dono sai de escopo. Empréstimos (`&` e `&mut`) permitem
usar o valor sem tomar posse, e lifetimes garantem que um empréstimo nunca
sobreviva ao dado emprestado. O conjunto dessas verificações é o **borrow
checker**, a análise que roda durante a compilação e não custa nada em tempo de
execução.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod04`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod04)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar a diferença entre stack e heap e como `String` é representada;
- aplicar as três regras de ownership e reconhecer quando um valor foi movido;
- escolher entre `move`, `clone` e `Copy` com critério;
- criar referências imutáveis e mutáveis e respeitar a regra um-ou-vários;
- usar NLL para entender por que um empréstimo termina no último uso;
- ler e corrigir diagnósticos do borrow checker;
- usar `&str` e `&[T]` em APIs em vez de `&String` e `&Vec<T>`;
- anotar lifetimes quando o compilador não consegue inferir;
- aplicar as três regras de elision e reconhecer armadilhas da edition 2024.

## Aulas

1. [Modelo de memória](./1-modelo-memoria.md): stack, heap e a representação de
   `String`.
2. [Ownership e move](./2-ownership-move.md): dono único, `move`, `Copy`,
   `clone` e `drop`.
3. [Borrowing e referências](./3-borrowing.md): `&`, `&mut`, NLL e o borrow
   checker na prática.
4. [Slices](./4-slices.md): `&str`, `&[T]`, ranges e APIs que aceitam
   empréstimo.
5. [Lifetimes e o borrow checker](./5-lifetimes-funcoes.md): anotação, elision
   e o caso do `longest`.
6. [Lifetimes em structs e métodos](./6-lifetimes-structs.md): structs com
   referência, `'static` e temporários na edition 2024.
7. [Laboratório](./7-laboratorio.md) (opcional): mover, emprestar, fatiar e
   anotar lifetimes sobre o CRUD.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você reaproveita o `Produto` do CRUD e transforma as funções em APIs com
empréstimo: `&Produto`, `&mut [Produto]`, `&str` no lugar de `String`, retorno
de referência com lifetime e uma `Vitrine<'a>` que guarda uma fatia. Cada passo
mostra o erro que o borrow checker produz antes da correção.

## Pré-requisitos

Este módulo assume os
[Módulos 02](../rust-module-2/index.md) e
[03](../rust-module-3/index.md):

- `Vec<T>`, `HashMap`, structs, enums e `Option<T>`;
- métodos com `&self`, `&mut self` e `self`;
- pattern matching com `if let`, `let else` e `match`.

Você **não** precisa ter entendido ownership até aqui. Este módulo existe
justamente para fechar essa lacuna.

## O que vem depois

No [Módulo 05](../rust-module-5/index.md) o foco passa para **traits e
generics**: como escrever código que funciona para vários tipos e como os
lifetimes que você aprendeu aqui são só um tipo de parâmetro genérico.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
