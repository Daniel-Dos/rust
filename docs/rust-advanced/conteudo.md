---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

Pré-requisito de toda a trilha: a **trilha básica completa** (Módulos 01 a 10) e
a **trilha intermediária completa** (Módulos 01 a 10). O projeto condutor é o
**`armazem`**, um serviço de chave-valor com motor de armazenamento próprio,
construído incrementalmente ao longo de 10 módulos. Os Módulos 01 a 05
estão publicados; os demais entram em ondas de dois.

## [Módulo 01: Arquitetura de sistemas e APIs em Rust](./rust-module-1/index.md)

- Fronteiras de crates e workspaces em escala: dependências acíclicas, regra
  do órfão, features aditivas e o grafo do `armazem`
- API pública e semver: newtypes validados, tipos opacos, `#[non_exhaustive]`,
  `#[must_use]`, trait selada, erros nomeados e o que quebra compatibilidade
- Ownership como fronteira de concorrência: mover, emprestar, handles `Clone`,
  `Arc`, `Send + Sync` na porta e lock guard fora da API
- Topologia: monólito modular, ator com estado privado, comandos moveis, canal
  limitado, backpressure, supervisão e quando separar processos
- Operação como requisito de arquitetura: configuração tipada, liveness,
  readiness, shutdown gracioso, erros de borda, observabilidade e ADRs

### 📌 Laboratório

Workspace `armazem` em quatro etapas cumulativas: domínio e porta validados,
adapter em memória sob contrato, configuração tipada e composition root com
CLI, prontidão, encerramento gracioso e códigos de saída.

---

## [Módulo 02: Concorrência avançada (memória, lock-free e atores)](./rust-module-2/index.md)

- Modelo de memória: happens-before, data races, `Ordering` (`Relaxed`,
  `Acquire`, `Release`, `AcqRel`, `SeqCst`) e o padrão de publicação segura
- Atomics, CAS, `try_update`, spinlock, ABA e indexed/tagged pointers
- Estruturas lock-free, filas limitadas e crates prontas (`crossbeam-queue`,
  `flume`, `arc-swap`), quando implementar e quando usar
- Sharding, atores, backpressure, contenção de cache e supervisão
- Testes determinísticos com `loom`, estresse com invariantes e critérios de
  revisão de código concorrente

### 📌 Laboratório

Evoluir o `armazem` em quatro etapas cumulativas: erros extensíveis e métricas
atômicas no core, `ArmazemSharded` com hash estável, crate `armazem-import` com
fila limitada e ator de importação, CLI com `--shards`, `--capacidade`,
`importar` e `metricas`, mais testes de estresse e modelo `loom`.

---

## [Módulo 03: Internals de `async` (`Future`, `Pin`, runtime e reactor)](./rust-module-3/index.md)

- `Future::poll` manual, `Context`, `Waker` e executor mínimo com fila de
  tarefas e `block_on`
- `Pin`/`Unpin`, auto-referências de futures `async` e combinadores seguros sem
  `unsafe`
- Cancelamento como `Drop`, cancel-safety, `Selecionar`, `Timeout` e sinal de
  shutdown
- Reactor com `mio`, readiness, tokens, edge-triggered com rechecagem e timers
  em heap de deadlines
- Como o Tokio organiza `current_thread`/`multi_thread`, I/O driver, time
  driver, blocking pool e testes determinísticos com tempo pausado, além de
  poll manual e `RelogioManual` no runtime próprio

### 📌 Laboratório

`armazem-runtime` e `armazem-server`: executor single-thread, reactor `mio`
com timers, adaptadores TCP assíncronos e servidor concorrente do `armazem`
com protocolo textual temporário, timeout de ociosidade, cancelamento de
conexões e shutdown gracioso.

---

## [Módulo 04: Redes e protocolos binários](./rust-module-4/index.md)

- TCP versus UDP, stream versus mensagem e framing por tamanho
- Cabeçalho binário de 16 bytes, big-endian, payloads prefixados e codec
  incremental que valida magic e limite antes de alocar
- Protocolo binário versionado do `armazem` (`GET`, `PUT`, `DELETE`, `SCAN`
  paginado) com erros estruturados
- Handshake `HELLO`/`WELCOME` por faixa de versões, máquina de estados da
  sessão, pipeline com `id` e compatibilidade entre versões
- Partial read/write, timeouts separados, fila de escrita limitada com
  backpressure, half-close, truncamento e testes com fluxo simulado

### 📌 Laboratório

Evoluir o `armazem` com `armazem-proto` e `armazem-client`: codec sem I/O,
handshake de versão, sessões, `GET`/`PUT`/`DELETE`/`SCAN`, limites, fila
limitada, half-close e testes determinísticos com fluxo simulado e loopback.

---

## [Módulo 05: Persistência de baixo nível](./rust-module-5/index.md)

- `write`, page cache, `sync_data`, `sync_all`, escrita parcial e troca
  atômica com `rename` mais sincronização do diretório
- Formato do WAL: LSN, tipo, flags, tamanho, payload, CRC32C, cauda truncada
  e corrupção no meio
- Segmentos rotativos, snapshot atômico, replay idempotente e descarte seguro
  de segmentos cobertos
- Índice LSM: memtable, SSTable, índice esparso, tombstones, compactação e
  comparação com B-tree
- Testes de crash com disco simulado, injeção de falha entre `write` e
  `fsync`, corte em qualquer byte do registro e verificação de corrupção

### 📌 Laboratório

Evoluir o `armazem` com `armazem-wal` e `armazem-persist`: WAL com CRC,
`fsync` configurável, snapshot com rotação de segmentos, servidor com
`--data-dir`, comando de verificação no CLI e testes de queda e corrupção.

---

## Módulo 06: `unsafe`, memória e FFI (planejado)

- Contratos de `unsafe`, UB e por que `unsafe` deve ser encapsulado
- `MaybeUninit`, `ManuallyDrop`, `repr(C)`, alinhamento e padding
- Abstrações seguras com `unsafe` interno e auditoria de `Send`/`Sync`
- FFI com C via `cc`: ownership na travessia, callbacks, `catch_unwind`,
  `bindgen` e `mmap` com `memmap2`

### 📌 Laboratório

WAL com `mmap` e wrapper 100% seguro sobre uma pequena lib C local de
checksum/compressão.

---

## Módulo 07: Performance de baixo nível e data-oriented design (planejado)

- Cache lines, SoA/AoS, layout de structs e false sharing
- Arenas, `Bytes`/`Cow`/`SmallVec`, alocação no caminho quente
- Parsing zero-copy e `memchr`
- SIMD/`std::arch`, autovectorização, detecção em runtime, PGO, BOLT e
  cachegrind

### 📌 Laboratório

Otimizar o parsing e o checksum do log/índice do `armazem` contra baseline
medido.

---

## Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência) (planejado)

- Modelos de falha, timeout, retry idempotente, jitter e circuit breaker
- Relógios monotônicos versus wall clock, Lamport e HLC
- Linearizabilidade, consistência causal, eventual e CAP na prática
- Quórum, leases, fencing tokens e testes com injeção de falhas

### 📌 Laboratório

Cluster simulado do `armazem` com quórum de escrita, leases com expiração e
fencing.

---

## Módulo 09: Sistemas distribuídos II (replicação, consenso e rebalanceamento) (planejado)

- Líder-seguidor, log de replicação, `applied_index` e snapshot
- Raft: termos, eleição, commit e propriedades de segurança
- Recovery, replay e compactação de log
- Consistent hashing, virtual nodes, migração e operação de membros

### 📌 Laboratório

Nós replicados em `localhost`: eleição, replicação do log, snapshot e
rebalanceamento.

---

## Módulo 10: Observabilidade, operação e caos (planejado)

- OpenTelemetry: traces, spans, contexto W3C, propagação e sampling
- Métricas e histogramas, cardinalidade, RED/USE e SLO
- Logs correlacionados, auditoria e feature flags
- Readiness/liveness, degradação, carga, caos e runbooks

### 📌 Laboratório

Cluster com OpenTelemetry, Prometheus, logs correlacionados, health checks e
cenário de caos.

---

## Projeto final (opcional)

Quando os 10 módulos estiverem publicados, o
[projeto final](./estrutura.md) integra tudo no `armazem` completo: WAL com
`mmap` e FFI, índice otimizado, cluster replicado com consenso, sharding,
benchmarks e observabilidade. A solução de referência fica em
`desafio-final-rust/avancado`. O projeto não bloqueia o certificado do módulo
nem o certificado do curso.
