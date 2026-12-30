---
sidebar_position: 1
sidebar_label: Estrutura da trilha
---

# Trilha intermediária

A trilha intermediária aprofunda os temas que a
[trilha básica](../rust-basic/estrutura.md) só apresentou: concorrência com
threads, `async` avançado, macros, persistência, arquitetura, mensageria,
segurança, performance, cache, resiliência, testes e entrega contínua. São **10 módulos** publicados, mais um
[projeto final opcional](./projeto-final.md) ao fim, com página publicada e,
como no básico, não bloqueia certificado nenhum.

:::warning[Pré-requisito]
Conclua a **trilha básica completa** (Módulos 01 a 10) antes desta trilha. O
módulo 01 intermediário já usa ownership, borrowing, lifetimes, `Result` e
`Send` sem reexplicar, e o projeto condutor é o `catalogo-api` do
[Módulo 10 do básico](../rust-basic/rust-module-10/index.md).
:::

## Projeto condutor

Em vez de exemplos soltos, a trilha evolui **um serviço só**: o `catalogo-api`
que você construiu no Módulo 10 do básico (workspace `catalogo`, `axum` +
`sqlx` + SQLite + Docker).

- Threads e sincronização entram primeiro como ferramenta isolada
  (importação de produtos em paralelo), sem HTTP no caminho: nada de axum,
  rota ou banco neste módulo. É um binário utilitário separado que só
  reaproveita os dados do catálogo (SKU, quantidade, preço).
- Da persistência avançada em diante, cada módulo mexe no `catalogo-api` de
  verdade: Postgres, configuração, mensageria, hardening, profiling, cache e
  resiliência.
- O [projeto final opcional](./projeto-final.md) fecha a trilha com o serviço
  completo em produção, em Postgres, com segurança, mensageria, cache Redis
  opcional e resiliência, testes avançados, performance medida e entrega
  contínua.

Os exemplos do repositório
[`lets-rust-codigo`](https://github.com/Daniel-Dos/lets-rust-codigo) aparecem em
dois formatos complementares:

- **`intermediario/catalogo-api`**: workspace acumulativo que mostra o estado
  final enxuto do `catalogo-api` depois dos dez módulos, no domínio `catalogo`.
  Sem marcos em commits ou tags, a evolução está descrita em
  [`docs/evolucao.md`](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md).
- **`intermediario/mod11` a `mod18`, `mod29` e `mod30`**: snippets isolados por
  módulo, cada um um projeto Cargo independente que espelha `static/code/` e
  não depende do workspace do Módulo 10.

A continuidade do `catalogo-api` também acontece no seu próprio projeto,
aplicando as mudanças indicadas na seção **Aplicando no `catalogo-api`** de
cada laboratório. A versão integrada de referência, mais completa e com o
domínio `biblioteca`, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

## Ordem dos módulos

1. **Módulo 01: Threads e sincronização**, disponível (veja o
   [índice do módulo](./rust-module-1/index.md)): `thread::spawn`/`join`,
   `thread::scope`, canais com backpressure, `Arc<Mutex>`/`RwLock`, atomics e
   `Send`/`Sync` em profundidade.
2. **Módulo 02: Async e Tokio avançados**, disponível (veja o
   [índice do módulo](./rust-module-2/index.md)): runtime, tasks, cancelamento,
   timeouts/retries/backoff, canais do Tokio e futures `!Send`.
3. **Módulo 03: Macros**, disponível (veja o
   [índice do módulo](./rust-module-3/index.md)): `macro_rules!`, repetição e
   higiene, exportação, proc-macros e quando não criar uma macro.
4. **Módulo 04: Persistência avançada com Postgres e sqlx**, disponível (veja
   o [índice do módulo](./rust-module-4/index.md)): dialeto e tipos,
   `PgPool` e migrations de Postgres aplicadas pelo código, queries verificadas
   em compilação e cache `.sqlx`,
   transações e isolamento, upserts e mapeamento de erros.
5. **Módulo 05: Arquitetura e serde avançado**, disponível (veja o
   [índice do módulo](./rust-module-5/index.md)): camadas e domínio puro,
   composition root, `serde` avançado, configuração tipada e erros por camada.
6. **Módulo 06: Mensageria com RabbitMQ e SQS**, disponível (veja o
   [índice do módulo](./rust-module-6/index.md)): fundamentos de entrega e
   DLQ, RabbitMQ com `lapin`, SQS via Floci, idempotência e ordem, shutdown
   gracioso e operação.
7. **Módulo 07: Segurança**, disponível (veja o
   [índice do módulo](./rust-module-7/index.md)): validação e menor privilégio,
   segredos, headers e CORS, Argon2id e JWT, auditoria de dependências com
   `cargo deny` e logs sem segredos nem PII.
8. **Módulo 08: Performance e profiling**, disponível (veja o
   [índice do módulo](./rust-module-8/index.md)): medição com `criterion`,
   profiling de CPU e heap, alocações e bloqueios em `async`, paralelismo com
   `rayon` e perfil de release com LTO.
9. **Módulo 09: Cache, Redis e resiliência**, disponível (veja o
   [índice do módulo](./rust-module-9/index.md)): cache-aside com TTL e
   invalidação, Redis com `redis`, chaves versionadas, pipeline e Lua, circuit
   breaker, bulkhead, fallback e testes com Redis real.
10. **Módulo 10: Testes avançados e entrega contínua**, disponível (veja o
    [índice do módulo](./rust-module-10/index.md)): estratégia e isolamento de
    testes, integração real com Postgres e Redis, `proptest`, tempo pausado,
    qualidade e cobertura em CI, entrega por digest, OIDC, smoke test,
    rollback e migração operacional.

A [ementa completa](./conteudo.md) lista o conteúdo e o laboratório de cada
módulo. Siga os módulos na ordem: o projeto condutor assume o estado deixado
pelo módulo anterior.

## Como acompanhar

1. Leia a [conteúdo programático](./conteudo.md).
2. Faça o laboratório de cada módulo, ele é opcional e não bloqueia o
   certificado, mas é onde o `catalogo-api` evolui de verdade.
3. Ao concluir os 10 módulos, faça o
   [projeto final opcional](./projeto-final.md) se quiser integrar tudo em um
   serviço completo e gere o
   [certificado do curso intermediário](./certificado.md). O projeto não
   bloqueia o certificado.
