---
sidebar_position: 0
sidebar_label: Threads e sincronização
pagination_label: 'Trilha intermediária: Módulo 01'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Threads e sincronização

No básico você viu `async`; aqui o foco é o modelo anterior a ele:
**threads do sistema operacional** (`std::thread`), canais e sincronização
clássica. É a base que o Tokio, o `rayon` e qualquer pool de workers usam por
baixo, e onde o Rust diverge de Java/Go: o compilador prova, em tempo de
compilação, que nada foi compartilhado sem sincronização.

O fio condutor é a **importação de produtos do catálogo**: validar milhares de
linhas brutas é trabalho de CPU paralelizável. Até o fim do módulo você monta
um worker pool completo sobre esse problema.

Não confunda com a API REST do básico: o `catalogo-api` (axum + SQLite) não
aparece neste módulo. Aqui o problema é anterior a ela, importar a planilha de
produtos que depois vai existir no catálogo.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod11`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod11)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- criar threads com `thread::spawn`, coletar resultados com `JoinHandle` e
  tratar o panic de uma thread como `Result`;
- emprestar dados locais para threads com `thread::scope`, sem clonar nem
  mover o que não precisa;
- comunicar threads por canal (`mpsc`), escolher fila limitada para ter
  backpressure e fechar filas com desconexão;
- montar um pool multi-worker sobre um único `Receiver` compartilhado;
- proteger estado com `Arc<Mutex<T>>` e `Arc<RwLock<T>>`, limitando o escopo
  do guard e decidindo o que fazer com poisoning;
- contar progresso e coordenar parada com atomics, escolhendo `Ordering`
  pelo que precisa ser publicado;
- ler um E0277 e corrigi-lo trocando `Rc`/`RefCell` pelo par certo
  (`Arc`/`Mutex`), em vez de lutar contra o borrow checker.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="corrida"
    alt="Quatro caranguejos Ferris correndo em raias numeradas, com uma lousa mostrando thread::spawn, representando threads trabalhando em paralelo."
    caption="Threads correm em paralelo; em Rust, nenhuma corrida de dados passa pelo compilador."
    size="small"
/>

</div>
</div>

## Aulas

1. [Threads, `JoinHandle` e `thread::scope`](./1-threads-escopo.md): `spawn`/
   `join`, propagação de panic e emprestar dados sem `'static`.
2. [Canais e backpressure](./2-canais-backpressure.md): `mpsc`,
   `sync_channel` limitado, `Sender` clonável e desconexão.
3. [Estado compartilhado](./3-estado-compartilhado.md): `Arc<Mutex<T>>` vs
   `Arc<RwLock<T>>`, escopo do guard, poisoning e lock ordering.
4. [Atomics e coordenação](./4-atomics-coordenacao.md): `AtomicUsize`/
   `AtomicBool`, `fetch_add` e `Ordering` na prática.
5. [`Send`, `Sync` e paralelismo](./5-send-sync-paralelismo.md): `Rc`/`RefCell`
   fora das threads, E0277 lido e corrigido, e uma amostra de `rayon`.
6. [Laboratório](./6-laboratorio.md) (opcional): worker pool
   `importador-produtos`.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você constrói o `importador-produtos`: um pool de workers que lê produtos
brutos de uma fila limitada, valida em paralelo, conta processados e
rejeitados com atomics e devolve o resultado ordenado e determinístico. Ele é
opcional, não bloqueia o certificado e usa só o que as aulas ensinaram.

## Pré-requisitos

Este módulo assume a trilha básica, em especial os
[Módulo 04](../../rust-basic/rust-module-4/index.md) (ownership, borrowing e
lifetimes: `move`, `'static` e escopo são metade desta aula 1),
[Módulo 05](../../rust-basic/rust-module-5/index.md) (traits: `Send`/`Sync`
são marker traits),
[Módulo 06](../../rust-basic/rust-module-6/index.md) (`Result` e `?`:
`join()` e canal falam a mesma língua) e o
[Módulo 10](../../rust-basic/rust-module-10/index.md), cujo `catalogo-api` é
o projeto que esta trilha continua evoluindo.

Nada de `unsafe` aqui: tudo é `std`, sem dependência nova.

## O que vem depois

O [Módulo 02: Async e Tokio avançados](../rust-module-2/index.md) aprofunda
runtime, cancelamento, timeouts/retries, canais do Tokio e futures `!Send`. Os
demais módulos da trilha aparecem na sidebar assim que forem publicados.
Enquanto isso, revise a [ementa](../conteudo.md) e o
[certificado do curso](../certificado.md).
