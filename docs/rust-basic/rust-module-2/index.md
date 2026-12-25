---
sidebar_position: 0
sidebar_label: Controle de fluxo, coleções e modelagem de dados
---

<div className="row">
<div className="col">

# Controle de fluxo, coleções e modelagem de dados

No Módulo 01 seus programas executavam de cima para baixo, sempre na mesma
ordem. Agora o programa passa a **decidir**, **repetir** e **guardar dados** em
estruturas que refletem o mundo real: listas de produtos, tabelas de preços e
tipos que representam um domínio.

Este é o módulo em que Rust deixa de parecer "só sintaxe" e começa a modelar
problemas.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod02`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod02)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever condições com `if`, `else if` e usar `if` como expressão;
- repetir blocos com `loop`, `while` e `for`, inclusive com `break` que devolve
  valor e rótulos;
- guardar sequências em `Vec<T>` e associações chave-valor em `HashMap`;
- modelar dados com `struct`, métodos em `impl` e tuple structs;
- representar alternativas com `enum` e ausência de valor com `Option<T>`;
- usar `match` e `if let` para tratar cada caso de forma exaustiva;
- construir um CRUD em memória nas versões com `Vec` e com `HashMap`.

## Aulas

1. [Controle de fluxo](./1-controle-fluxo.md): `if` como expressão, laços,
   rótulos e uma primeira olhada no `match`.
2. [Vetores](./2-vetores.md): `Vec<T>`, `push`/`pop`, indexação segura com
   `.get()` e a regra de não misturar `&` com `&mut`.
3. [Mapas](./3-mapas.md): `HashMap`, `entry().or_insert()` e por que a ordem
   de iteração não é garantida.
4. [Structs](./4-structs.md): dados nomeados, métodos com `&self` e
   `&mut self`, field init shorthand e tuple structs.
5. [Enums e `Option`](./5-enums-option.md): variantes com dados diferentes,
   `match`, `if let` e por que Rust não tem `null`.
6. [Laboratório](./6-laboratorio.md) (opcional): CRUD de produtos em memória,
   em duas versões, com um desafio de estoque e status.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você vai construir um **CRUD de produtos em memória**, com Create, Read, Update
e Delete. Primeiro com `Vec<Produto>`, em que a busca percorre a lista; depois
com `HashMap<u32, Produto>`, em que o id é a chave e o acesso é direto.

No desafio final, cada produto ganha `estoque` e um `Status` (`Ativo` ou
`Inativo`), com um método `descricao()`.

## Pré-requisitos

Este módulo assume o [Módulo 01: Introdução e fundamentos](../rust-module-1/index.md):

- criar e executar projetos com `cargo`;
- variáveis, `mut`, shadowing e constantes;
- tipos primitivos, `String` e `&str` em nível introdutório;
- tuplas, arrays e operadores.

Você não precisa dominar ownership ainda. Os exemplos usam referências (`&` e
`&mut`) e movem valores apenas o suficiente para trabalhar com coleções e
structs; o modelo completo vem no Módulo 04.

## O que vem depois

No [Módulo 03](../rust-module-3/index.md) você aprofunda **funções e pattern
matching**: parâmetros, retorno, `match` com guards, `while let` e design
idiomático com tipos, usando o CRUD deste módulo como base.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
