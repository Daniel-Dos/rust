---
sidebar_position: 0
sidebar_label: Web, async e deploy
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Web, async e deploy

Um serviço HTTP real junta tudo o que você viu até aqui: tipos, traits,
tratamento de erros, módulos, testes e Cargo. Neste módulo você monta uma API
assíncrona com `axum`, persiste em SQLite com `sqlx`, instrumenta com `tracing`
e métricas, e empacota tudo em uma imagem Docker non-root.

O fio condutor é o **catálogo de itens** do laboratório. Ele começa como um
workspace com domínio separado da API, ganha rotas CRUD, validação, banco,
observabilidade e, por fim, um `compose.yaml` com healthcheck.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod10`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod10)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar por que um `Future` é lazy e o que um runtime faz;
- criar tarefas com `tokio::spawn`, combiná-las com `join!` e `select!`, aplicar
  `timeout` e mover trabalho bloqueante para `spawn_blocking`;
- reconhecer quando um valor não pode atravessar um `await` por não ser `Send`;
- montar um `Router` do `axum` com `State`, extractors de path, query e body,
  fallback e middleware;
- modelar JSON com `serde`, validar a entrada e responder com os status HTTP
  corretos, incluindo Problem Details (RFC 9457);
- usar `sqlx` com pool, migrations aplicadas pelo `sqlx-cli`, queries em
  runtime, `FromRow`, transações e `RETURNING`;
- mapear erros de banco para 404, 409, 503 e 500 sem vazar detalhes internos;
- instrumentar a API com logs JSON, spans por requisição, request id e métricas
  Prometheus;
- separar liveness de readiness e encerrar o servidor com graceful shutdown;
- construir uma imagem multi-stage, rodar como usuário sem privilégios e
  publicar no GHCR pelo CI.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="axum"
    alt="Ferris de óculos diante de um servidor HTTP, cercado por Tokio, Axum, async/await, tasks, concorrência e sqlx."
    caption="Async, HTTP, banco e deploy no mesmo projeto."
    size="small"
/>

</div>
</div>

## Aulas

1. [`async`/`await` e Tokio](./1-async-tokio.md): Future lazy, runtime, tasks,
   `join!`, `select!`, timeout e `Send`.
2. [HTTP com `axum`](./2-axum-http.md): Router, handlers, `State`, extractors,
   fallback e middleware.
3. [JSON, validação e erros HTTP](./3-json-validacao.md): `serde`, status
   codes, validação e Problem Details.
4. [Banco de dados com `sqlx`](./4-sqlx-banco.md): pool, migrations com
   `sqlx-cli`, `query_as`, `FromRow`, transações e erros.
5. [Observabilidade](./5-observabilidade.md): `tracing`, request id, métricas
   Prometheus, health checks e graceful shutdown.
6. [Docker e deploy](./6-docker-deploy.md): multi-stage, imagem non-root,
   compose com Postgres e CI para GHCR.
7. [Laboratório](./7-laboratorio.md) (opcional): API `catalogo-api` completa.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você constrói o workspace `catalogo`, com `catalogo-core` (domínio e validação)
e `catalogo-api` (HTTP, banco e observabilidade). Os exemplos rodam com SQLite,
sem exigir Docker para acompanhar. O Postgres aparece no `compose.yaml` como
caminho de produção opcional.

## Pré-requisitos

Este módulo assume os
[Módulos 04](../rust-module-4/index.md),
[05](../rust-module-5/index.md),
[06](../rust-module-6/index.md),
[07](../rust-module-7/index.md),
[08](../rust-module-8/index.md) e
[09](../rust-module-9/index.md):

- ownership, empréstimos e lifetimes;
- traits, generics e trait objects;
- `Result`, `?` e erros customizados;
- coleções, closures e iteradores;
- módulos, workspace e `Cargo.toml`;
- testes, `clippy` e CI.

Também ajuda já ter usado `HTTP`, JSON e SQL em outra linguagem. O módulo foca
no que muda em Rust, não em explicar o protocolo do zero.

## O que vem depois

Este é o último módulo da trilha básica. Com ele você consegue entregar um
serviço pequeno de ponta a ponta: API, banco, logs, métricas, container e
pipeline.

Se quiser um projeto maior para praticar, o [desafio final](../objetivo.md)
(opcional) propõe uma API de biblioteca completa, com milestones, critérios de
aceite e rubrica. Depois, consulte o [certificado do curso](../certificado.md),
revise a [ementa](../conteudo.md) e escolha um projeto próprio para aplicar o
que aprendeu.
