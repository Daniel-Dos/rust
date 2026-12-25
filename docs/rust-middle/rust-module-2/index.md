---
sidebar_position: 0
sidebar_label: Async e Tokio avançados
pagination_label: 'Trilha intermediária: Módulo 02'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Async e Tokio avançados

No Módulo 10 do básico você viu o essencial: `Future` lazy, `#[tokio::main]`,
`spawn`, `join!`, `select!`, `timeout` e `spawn_blocking`. Agora o foco é o que
decide se um serviço assíncrono aguenta produção: **qual runtime usar**, como
**cancelar** trabalho sem deixar estado pela metade, como aplicar
**timeout/retry/backoff** sem multiplicar carga e como **coordenar** tasks com
os canais certos do Tokio.

O fio condutor continua a importação de produtos do catálogo, agora do lado
assíncrono: em vez de threads do sistema operacional, o importador vira um
conjunto de tasks com fila limitada, limite de concorrência e parada
coordenada.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="rapido"
    alt="Ferris correndo em alta velocidade, representando tasks assíncronas que avançam enquanto esperam I/O."
    caption="Async não é thread: é trabalho que cede a vez enquanto espera."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod12`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod12)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escolher entre runtime `multi_thread` e `current_thread` e explicar o custo
  de cada um;
- agrupar tasks dinâmicas com `JoinSet` e mover trabalho bloqueante para
  `spawn_blocking`;
- cancelar trabalho com `abort` e `select!`, reconhecendo pontos seguros e
  inseguros de cancelamento;
- aplicar timeout por tentativa, retry limitado e backoff exponencial com teto;
- coordenar tasks com `mpsc` limitado, `watch`, `Notify` e `Semaphore`;
- identificar um future `!Send`, usar `LocalSet`/`spawn_local` quando fizer
  sentido e criar um runtime manual com `block_on`.

## Aulas

1. [Runtime e tasks](./1-runtime-tasks.md): `multi_thread` vs `current_thread`,
   `JoinSet` e `spawn_blocking`.
2. [Cancelamento](./2-cancelamento.md): `abort`, `select!`, cancel-safety e
   parada cooperativa.
3. [Timeouts, retries e backoff](./3-timeouts-retries-backoff.md): resiliência
   sem tempestade de retentativas.
4. [Canais e sincronização do Tokio](./4-canais-tokio.md): `mpsc`, `watch`,
   `Notify` e `Semaphore`.
5. [`Send`, futures locais e runtime manual](./5-send-local-runtime.md):
   `!Send`, `LocalSet` e `Runtime::new`.
6. [Laboratório](./6-laboratorio.md) (opcional): `importador-async`.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você monta o `importador-async`: fila limitada, consumidores concorrentes,
busca de preço com timeout e retry, limite de concorrência com `Semaphore` e
parada coordenada com `watch`. Todos os passos rodam no Playground; no fim, uma
seção curta mostra como encaixar o mesmo desenho no `catalogo-api`.

## Pré-requisitos

Este módulo assume o [Módulo 10 do básico](../../rust-basic/rust-module-10/index.md)
(`async`/`await`, Tokio, `axum` e `sqlx`) e o
[Módulo 01 desta trilha](../rust-module-1/index.md) (threads, canais, locks e
atomics). Você vai comparar os dois modelos o tempo todo.

## O que vem depois

O [Módulo 03: Macros](../rust-module-3/index.md) aprofunda `macro_rules!` e
proc-macros, sempre com o `catalogo-core` e o `catalogo-api` como projeto
condutor. Os demais módulos da trilha aparecem na sidebar assim que forem
publicados. Enquanto isso, revise a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
