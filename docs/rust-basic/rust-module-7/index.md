---
sidebar_position: 0
sidebar_label: Coleções e iteradores
---

<div className="row">
<div className="col">

# Coleções e iteradores

No Módulo 02 você usou `Vec` e `HashMap` para o CRUD. Agora o foco é o que ficou
de fora: operações avançadas de `Vec`, conjuntos, `BTreeMap`, closures e o trait
`Iterator`, que transforma laços em pipelines declarativos.

A ideia central é **processar dados sem materializar etapas intermediárias**.
Um `iter().filter(...).map(...).collect()` percorre a coleção uma vez, sem criar
um vetor para cada passo. Você vai aprender quando essa economia importa e
quando um `for` explícito é mais claro.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod07`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod07)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- usar operações avançadas de `Vec` e slices sem copiar dados;
- escolher entre `Vec`, `HashMap`, `HashSet`, `BTreeMap` e `BTreeSet`;
- escrever closures com `Fn`, `FnMut` e `FnOnce`;
- entender laziness e compor adaptadores de `Iterator`;
- consumir iteradores com `collect`, `fold`, `sum`, `any` e `partition`;
- implementar `Iterator` e `IntoIterator` para tipos próprios;
- evitar `collect` intermediário e clones desnecessários.

## Aulas

1. [`Vec` e slices além do básico](./1-vec-avancado.md): capacidade, `split_at`,
   janelas, ordenação e busca binária.
2. [Mapas e conjuntos além do `HashMap`](./2-mapas-conjuntos.md): `HashSet`,
   `BTreeMap`, `BTreeSet` e escolha de estrutura.
3. [Closures](./3-closures.md): captura, `move` e os traits `Fn`.
4. [O trait `Iterator`](./4-iterator.md): `next`, laziness e adaptadores.
5. [Consumo e coleta](./5-consumo-coleta.md): `collect`, `fold`, `partition` e
   `Result` em pipelines.
6. [Iteradores customizados](./6-iteradores-customizados.md): implementar
   `Iterator`, `impl Iterator` e `IntoIterator`.
7. [Laboratório](./7-laboratorio.md) (opcional): pipeline de pedidos com
   coleções, closures e iteradores.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você constrói um pipeline de pedidos: conta status com `HashMap`, ordena com
closures, filtra e transforma com iteradores, coleta em `Vec`/`HashMap` e fecha
com um iterador customizado. Não é outro CRUD: o objetivo é processar dados, não
repetir o que o Módulo 02 já fez.

## Pré-requisitos

Este módulo assume os
[Módulos 02](../rust-module-2/index.md),
[04](../rust-module-4/index.md),
[05](../rust-module-5/index.md) e
[06](../rust-module-6/index.md):

- `Vec` e `HashMap` básicos, incluindo `push`, `get`, `entry` e iteração com
  `for`;
- ownership, empréstimos e slices;
- traits, generics e `impl Trait`;
- `Result`, `Option` e o operador `?`.

Se você fez o Módulo 02, não precisa reler a introdução de `Vec` e `HashMap`.
As duas primeiras aulas partem do que já foi visto e aprofundam.

## O que vem depois

No [Módulo 08](../rust-module-8/index.md) o foco passa para **módulos, crates e
Cargo**: organizar o projeto em lib, bin e workspace. O pipeline que você
escreveu aqui vira uma biblioteca testável e reutilizável.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
