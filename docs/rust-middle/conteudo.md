---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

Pré-requisito de toda a trilha: a **trilha básica completa** (Módulos 01 a
10). O projeto condutor é o `catalogo-api` do Módulo 10 do básico, evoluindo
módulo a módulo. Os Módulos 01 a 10 e o projeto final opcional estão
publicados.

O estado final enxuto dessa evolução, no domínio `catalogo`, está no workspace
acumulativo
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api),
com a evolução por módulo em
[`docs/evolucao.md`](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md).
Os snippets isolados de cada módulo continuam em `lets-rust-codigo`, e a
solução de referência completa, no domínio `biblioteca`, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

## [Módulo 01: Threads e sincronização](./rust-module-1/index.md)

- `thread::spawn`, `JoinHandle` e propagação de panic
- `thread::scope`: emprestar dados locais com segurança
- `mpsc` e `sync_channel`: fila limitada, backpressure e desconexão
- `Arc<Mutex<T>>` e `Arc<RwLock<T>>`: guard, poisoning e lock ordering
- Atomics (`AtomicUsize`, `AtomicBool`) e `Ordering` na prática
- `Send`/`Sync`, erro E0277 e uma amostra de `rayon`

### 📌 Laboratório

Worker pool `importador-produtos`: fila limitada, N workers, contagens exatas
via atomics e resultado ordenado.

---

## [Módulo 02: Async e Tokio avançados](./rust-module-2/index.md)

- Runtime `multi_thread` vs `current_thread`, tasks, `JoinSet` e
  `spawn_blocking`
- Cancelamento com `abort` e `select!`, cancel-safety e parada cooperativa
- Timeouts por tentativa, retries com limite, backoff exponencial e jitter
- Canais e sincronização do Tokio (`mpsc`, `watch`, `Notify` e `Semaphore`)
- `Send` entre `await`s, futures `!Send`, `LocalSet` e runtime manual

### 📌 Laboratório

Importador assíncrono com fila limitada, consumidores concorrentes,
timeout/retry, semáforo e parada coordenada.

---

## [Módulo 03: Macros](./rust-module-3/index.md)

- `macro_rules!`: braços, fragmentos e expansão em compilação
- Repetição `$( ... ),*`, separadores e higiene com `$crate`
- `#[macro_export]`, `cargo expand` e limites da macro declarativa
- Proc-macros: derives, attributes e function-like com `syn` e `quote`
- Macros do ecossistema e o critério para não criar uma

### 📌 Laboratório

Macros de validação `validar_campos!` e `validar_ou_erro!` no `catalogo-core`,
acumulando erros e mapeando para a borda HTTP.

---

## [Módulo 04: Persistência avançada com Postgres e sqlx](./rust-module-4/index.md)

- Do SQLite ao Postgres: dialeto, tipos, `PgPool` e compose
- Pool, conexões, `PgPoolOptions` e migrations de Postgres aplicadas pelo
  código com `sqlx::migrate!`, advisory lock e expand/contract
- Queries compile-time com `query!`/`query_as!`, cache `.sqlx` e `QueryBuilder`
- Transações, isolamento, `RETURNING` e retry em conflito de serialização
- Upserts, constraints, SQLSTATE e mapeamento de erros

### 📌 Laboratório

Migrar o `catalogo-api` para Postgres com pool, migrations próprias de Postgres
aplicadas pelo código, queries verificadas em compilação, transação no pedido e
erros mapeados.

---

## [Módulo 05: Arquitetura e serde avançado](./rust-module-5/index.md)

- Camadas e domínio puro: invariantes no `catalogo-core` e conversão de DTOs
- Composition root: portas com traits, adapters e injeção de dependência
- `serde` avançado: `flatten`, renomes, aliases, `try_from`/`into` e formatos
- Configuração tipada por arquivo e ambiente, com precedência e segredos
  mascarados
- Erros por camada, `IntoResponse` e Problem Details (RFC 9457)

### 📌 Laboratório

Reorganizar o `catalogo-api` com domínio puro, DTOs em `serde`, configuração
tipada, composição explícita e erros por camada.

---

## [Módulo 06: Mensageria com RabbitMQ e SQS](./rust-module-6/index.md)

- Fundamentos: fila, competing consumers, ack/nack, redelivery, DLQ e
  at-least-once versus exactly-once efetivo
- RabbitMQ com `lapin`: topologia durável, publisher confirm, prefetch, DLX e
  reconstrução de consumo
- SQS com Floci: fila e DLQ com Redrive Policy, long polling, visibility
  timeout, FIFO, batching e clientes em outras linguagens
- Idempotência com inbox no Postgres, `correlation_id`, poison message, retry
  com backoff e ordem
- Shutdown gracioso com `CancellationToken`, testes com filas reais,
  observabilidade e checklist de operação

### 📌 Laboratório

Publicar e consumir a importação do catálogo em SQS via Floci, com ack/nack,
DLQ, inbox idempotente no Postgres e shutdown gracioso.

---

## [Módulo 07: Segurança](./rust-module-7/index.md)

- Validação na fronteira, DTOs, binds parametrizados, allowlist de ordenação e
  role de banco sem DDL
- Segredos com `secrecy`, CORS por allowlist, headers de segurança e headers
  sensíveis
- Argon2id, JWT bearer com `jsonwebtoken`, extractor `Autenticado` e distinção
  entre `401` e `403`
- `cargo audit` versus `cargo deny`, `deny.toml`, CI e checklist de hardening
- Logs estruturados sem segredos nem PII, auditoria separada e teste de
  redação

### 📌 Laboratório

Endurecer o `catalogo-api` contra Postgres real em quatro etapas cumulativas
(fronteira e role mínima, segredos/CORS/headers, login JWT com papéis, logs
redigidos e auditoria) e validar dependências com `cargo deny check`.

---

## [Módulo 08: Performance e profiling](./rust-module-8/index.md)

- Medir antes de otimizar: baseline, `criterion`, warm-up, amostras,
  `std::hint::black_box` e armadilhas de microbenchmark
- Profiling: CPU time versus wall time, símbolos, `perf`, `cargo flamegraph`,
  `samply`, `pprof`, leitura de flame graph, `dhat` e `RuntimeMetrics`
- Alocações, clones e bloqueios escondidos em async: `&str`/`Cow`, capacidade,
  `MutexGuard` e `.await`, `spawn_blocking` e canais limitados
- Paralelismo com `rayon` quando compensa: `par_iter`, `fold`/`reduce`, lei de
  Amdahl, speedup medido e quando não usar
- Profile de release: `dev`/`release`/`bench`, `opt-level`, LTO,
  `codegen-units`, `strip`, `target-cpu=native` e validação pós-otimização

### 📌 Laboratório

Benchmarkar o pipeline de importação do catálogo em quatro etapas cumulativas
(baseline com `criterion`, diagnóstico de alocações e fases, otimização com
empréstimos e `rayon`, release com LTO e validação), mantendo checksum e
contagem iguais.

---

## [Módulo 09: Cache, Redis e resiliência](./rust-module-9/index.md)

- Fundamentos de cache: cache-aside, TTL, invalidação, cache negativo e
  stampede
- Redis com `redis`: conexão, comandos, `SET NX PX`, pipeline e scripts Lua
- Cache distribuído no catálogo: chaves versionadas, JSON, jitter e
  invalidação na escrita
- Resiliência: timeout, circuit breaker, bulkhead, fallback e health checks
- Observabilidade e testes com Redis real, isolamento de chaves e operação de
  memória

### 📌 Laboratório

Cache do catálogo em quatro etapas cumulativas: memória com TTL, Redis com
invalidação, circuit breaker com fallback e métricas com testes isolados.

---

## [Módulo 10: Testes avançados e entrega contínua](./rust-module-10/index.md)

- Estratégia de testes, isolamento de dados, determinismo, relógio injetado e
  fakes
- Integração com Postgres e Redis reais: feature gate, schema e prefixo
  isolados, limpeza e `AssertSqlSafe`
- Property-based tests com `proptest`, contrato de `serde` e tempo pausado no
  Tokio (`start_paused`, `test-util`)
- Qualidade em CI: `fmt`, `clippy`, matriz, cache, `cargo llvm-cov`, `cargo
  deny` e serviços com health check
- Entrega contínua: imagem por digest, environments, secrets e OIDC, smoke
  test, rollback e `sqlx migrate` operacional

### 📌 Laboratório

Testes confiáveis em quatro etapas cumulativas: determinismo com relógio
injetado e fake, propriedades com roundtrip JSON, tempo pausado com retry e
timeout, e integração isolada em Postgres e Redis.

---

## [Projeto final (opcional)](./projeto-final.md)

Ao fim dos 10 módulos, um projeto final opcional coloca tudo em um serviço só:
o mesmo domínio de biblioteca do desafio do básico (autores, livros e
empréstimos), agora com Postgres 17, autenticação e papéis, auditoria,
importação CSV, outbox transacional com RabbitMQ e inbox idempotente,
cache Redis opcional com resiliência, testes de propriedade e tempo pausado,
observabilidade, performance medida, CI com cobertura e entrega contínua com
rollback. A solução de referência fica na
pasta `intermediario/` do repositório
[desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust), ao lado
da solução do básico em `basico/`. Não bloqueia o certificado.
