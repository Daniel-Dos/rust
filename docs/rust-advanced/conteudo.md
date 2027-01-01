---
sidebar_position: 2
sidebar_label: Conteúdo programático
---

# Conteúdo programático

Pré-requisito de toda a trilha: a **trilha básica completa** (Módulos 01 a 10) e
a **trilha intermediária completa** (Módulos 01 a 10). O projeto condutor é o
**`armazem`**, um serviço de chave-valor com motor de armazenamento próprio,
construído incrementalmente ao longo de 10 módulos. Os Módulos 01 a 10
estão publicados e a trilha avançada está completa.

## [Módulo 01: Arquitetura de sistemas e APIs em Rust](./rust-module-1/index.md)

- Fronteiras de crates e workspaces em escala: dependências acíclicas, regra
  do órfão, features aditivas e o grafo do `armazem`
- API pública e semver: newtypes validados, tipos opacos, `#[non_exhaustive]`,
  `#[must_use]`, trait selada, erros nomeados e o que quebra compatibilidade
- Ownership como fronteira de concorrência: mover, emprestar, handles `Clone`,
  `Arc`, `Send + Sync` na porta e lock guard fora da API
- Topologia: monólito modular, ator com estado privado, comandos móveis, canal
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

## [Módulo 06: `unsafe`, memória e FFI](./rust-module-6/index.md)

- Contratos de `unsafe`, UB e por que `unsafe` deve ser encapsulado em uma
  API segura, com `SAFETY` e `#![deny(unsafe_op_in_unsafe_fn)]`
- `MaybeUninit`, `ManuallyDrop`, `#[repr(C)]`, `offset_of!`, alinhamento,
  padding e inicialização campo a campo
- Abstrações seguras com `UnsafeCell`, máquina de estados em atomics,
  publicação `Release`/`Acquire` e auditoria de `Send`/`Sync`
- FFI com C via `cc`: `CString`/`CStr`, ownership na travessia, callbacks
  `extern "C"`, `catch_unwind` antes da ABI, `bindgen` e atributos `unsafe` da
  edition 2024
- `mmap` com `memmap2`: arquivo vazio, contrato de imutabilidade, risco de
  `SIGBUS`, validação de limites e leitura de snapshot/segmentos

### 📌 Laboratório

Evoluir o `armazem` com `armazem-ffi` (wrapper 100% seguro sobre lib C local
de CRC32C e compressão RLE) e `armazem-mmap` (leitura de segmentos e snapshot
por `mmap`), snapshot v2 comprimido `ARMZ` com leitura retrocompatível de
`ARMS`, flag `--mmap` na CLI e no servidor, e testes de robustez com corte em
toda a cauda e corrupção no meio.

---

## [Módulo 07: Performance de baixo nível e data-oriented design](./rust-module-7/index.md)

- Cache lines, localidade espacial, AoS versus SoA, padding, alinhamento e
  false sharing
- Alocação no caminho quente: arenas com offsets, `Cow`, `SmallVec` e `Bytes`
- Parsing zero-copy com fatias, validação de limites sem pânico e `memchr`
- SIMD com `std::arch`, `#[target_feature]`, autovectorização, detecção em
  runtime e fallback portátil
- Medição com baseline, oráculo de equivalência, aquecimento, `black_box`,
  amostras e mediana; `cachegrind`, `cargo asm`, PGO e BOLT

### 📌 Laboratório

Otimizar o caminho quente do `armazem` contra o baseline do `armazem-wal`:
CRC32C com SSE4.2 e fallback, parsing zero-copy do WAL, índice compacto SoA
com busca binária e benchmark `armazem-bench` com aquecimento e mediana.

---

## [Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência)](./rust-module-8/index.md)

- Modelos de falha, timeout, deadline, retry idempotente, backoff com jitter e
  circuit breaker
- Relógios monotônicos versus relógio de parede, Lamport e HLC
- Linearizabilidade, consistência causal, eventual e CAP/PACELC na prática
- Quórum de escrita e leitura (`W + R > N`), leases com expiração e fencing
  tokens
- Testes determinísticos com relógio manual, rede simulada com falhas e
  invariantes

### 📌 Laboratório

Construir o cluster simulado do `armazem` em quatro etapas: transporte e
relógio determinísticos, quórum de escrita/leitura, leases com expiração e
fencing tokens, e injeção de falhas com cenário completo reproduzível.

---

## [Módulo 09: Sistemas distribuídos II (replicação, consenso e rebalanceamento)](./rust-module-9/index.md)

- Replicação de máquina de estados: líder-seguidor, log com índice e termo,
  `commit_index` e `applied_index`
- Raft: termos, eleição, voto com log atualizado, log matching, commit por
  maioria e propriedades de segurança
- Snapshot com checksum, compactação do log, recuperação e seguidor atrasado
- Consistent hashing com nós virtuais, plano de migração e operação de
  membros
- Operação de membros, cluster em `localhost` e testes de invariantes

### 📌 Laboratório

Construir o cluster replicado em quatro etapas cumulativas: log líder-seguidor
com commit por maioria, eleição e termos no estilo Raft, snapshot com
compactação e recuperação, e consistent hashing com rebalanceamento, com
roteiro de integração em transporte TCP de `localhost`.

---

## [Módulo 10: Observabilidade, operação e caos](./rust-module-10/index.md)

- Traces, spans, contexto W3C `traceparent`, propagação e estratégias de
  amostragem
- Métricas e histogramas, cardinalidade, RED/USE, SLI/SLO, orçamento de erro
  e burn rate
- Logs estruturados correlacionados, redação de dados sensíveis, auditoria e
  feature flags com rollout determinístico
- Readiness, liveness, modos de degradação, limite de carga, drenagem e
  runbooks
- Experimentos de caos, testes de carga, operação de incidentes e postmortem
  sem culpa

### 📌 Laboratório

Instrumentar o `armazem` em quatro etapas cumulativas: tracing com contexto
W3C, métricas/histogramas/SLO, logs/auditoria/feature flags e máquina de
estados de operação com experimento de caos determinístico.

---

## Projeto final (opcional)

Os 10 módulos estão publicados e o
[projeto final](./projeto-final.md) integra tudo no `armazem` completo: WAL com
`mmap` e FFI, índice otimizado, cluster replicado com consenso sobre TCP,
sharding, perfil rápido, benchmarks e observabilidade no serviço real. A solução de referência fica em
`desafio-final-rust/avancado`. O projeto não bloqueia o certificado do módulo
nem o certificado do curso.
