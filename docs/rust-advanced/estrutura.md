---
sidebar_position: 1
sidebar_label: Estrutura da trilha
---

# Trilha avançada

A trilha avançada é para quem já domina a linguagem e quer projetar e operar
sistemas Rust de verdade: arquitetura e APIs, concorrência de baixo nível,
internals de `async`, redes, persistência com WAL, `unsafe` e FFI, performance
data-oriented, sistemas distribuídos e observabilidade. São **10 módulos**
(`mod19` a `mod28` em `static/code/`); os Módulos 01 a 04 já estão
publicados e os demais entram em ondas de dois.

:::warning[Pré-requisito]
Conclua a [trilha básica](../rust-basic/estrutura.md) e a
[trilha intermediária](../rust-middle/estrutura.md). A trilha avançada assume
ownership, lifetimes, traits, threads, `async` com Tokio, Postgres, camadas,
mensageria, segurança e profiling, sem reexplicá-los.
:::

## Projeto condutor: `armazem`

O projeto condutor é o **`armazem`**, um serviço de chave-valor com motor de
armazenamento próprio. Ele é construído incrementalmente desde o Módulo 01:
workspace, domínio e porta; store com sharding e atomics no Módulo 02; runtime
e protocolo próprios; WAL com `mmap` e FFI; performance; consenso e replicação;
e observabilidade. A cada módulo o laboratório parte do estado funcional
anterior e termina com algo executável e testável.

O `catalogo-api` das trilhas básica e intermediária não é evoluído pelos
módulos avançados: `unsafe`, WAL, consenso e data-oriented design caem de
forma natural em um motor de armazenamento, não no CRUD de catálogo. O método continua o mesmo: domínio modelado, camadas, testes de contrato,
operação e medir antes de otimizar.

Os exemplos do repositório
[`lets-rust-codigo`](https://github.com/Daniel-Dos/lets-rust-codigo) são
snippets isolados por módulo que espelham `static/code/`; os laboratórios
também estão lá em estado final executável. A evolução do seu próprio
`armazem` é guiada pelas aulas e pelos laboratórios de cada módulo. A
implementação integrada completa entra em
[`desafio-final-rust/avancado`](https://github.com/Daniel-Dos/desafio-final-rust)
quando a trilha for concluída.

## Ordem dos módulos

1. **Módulo 01: Arquitetura de sistemas e APIs em Rust**, disponível (veja o
   [índice do módulo](./rust-module-1/index.md)): fronteiras de crates e
   workspaces, API pública e semver, ownership como fronteira de concorrência,
   topologia com atores e supervisão, operação como requisito de arquitetura e
   laboratório do workspace `armazem`.
2. **Módulo 02: Concorrência avançada (memória, lock-free e atores)**,
   disponível (veja o [índice do módulo](./rust-module-2/index.md)): modelo de
   memória e `Ordering`, CAS, ABA, spinlock, filas limitadas e crates prontas,
   sharding, atores com backpressure, `loom`, estresse e laboratório do store
   sharded.
3. **Módulo 03: Internals de `async` (`Future`, `Pin`, runtime e reactor)**,
   disponível (veja o [índice do módulo](./rust-module-3/index.md)): `poll`
   manual, `Waker`, `Pin`/`Unpin`, combinadores e cancel-safety, executor,
   reactor `mio`, timers, como o Tokio organiza o runtime e o teste
   equivalente em Tokio, testes determinísticos e laboratório do
   `armazem-runtime` e `armazem-server`.
4. **Módulo 04: Redes e protocolos binários**, disponível (veja o
   [índice do módulo](./rust-module-4/index.md)): TCP e UDP, framing por
   tamanho, codec binário com cabeçalho de 16 bytes, `GET`/`PUT`/`DELETE`/`SCAN`,
   handshake de versão, máquina de estados da sessão, partial read/write,
   timeouts, fila limitada com backpressure, half-close e testes com fluxo
   simulado.
5. **Módulo 05: Persistência de baixo nível**, disponível (veja o
   [índice do módulo](./rust-module-5/index.md)): durabilidade e `fsync`,
   formato do WAL com CRC32C, segmentos, snapshot atômico, replay idempotente,
   índice LSM com compactação e testes de crash com disco simulado.
6. **Módulo 06: `unsafe`, memória e FFI**, planejado: contratos de `unsafe`,
   UB, `MaybeUninit`/`ManuallyDrop`, layout, `repr(C)`, abstrações seguras,
   FFI com C (`cc`), ownership na travessia e `mmap` com `memmap2`.
7. **Módulo 07: Performance de baixo nível e data-oriented design**, planejado:
   cache lines, SoA/AoS, false sharing, arenas, `Bytes`/`Cow`/`SmallVec`,
   parsing zero-copy, SIMD, PGO e cachegrind.
8. **Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência)**,
   planejado: timeout, retry idempotente, jitter, circuit breaker, relógios
   Lamport/HLC, consistência, quórum, leases e fencing.
9. **Módulo 09: Sistemas distribuídos II (replicação, consenso e
   rebalanceamento)**, planejado: líder-seguidor, log de replicação, Raft,
   snapshot e replay, consistent hashing, membros e split-brain.
10. **Módulo 10: Observabilidade, operação e caos**, planejado: OpenTelemetry,
    spans e contexto W3C, métricas e histogramas, RED/USE e SLO, logs
    correlacionados, readiness/liveness e cenário de caos.

A [ementa completa](./conteudo.md) detalha o conteúdo e o laboratório de cada
módulo. Siga na ordem: cada módulo assume o estado deixado pelo anterior.

## Como acompanhar

1. Leia o [conteúdo programático](./conteudo.md).
2. Faça as aulas e o laboratório do Módulo 01 para montar o `armazem` e
   compare com
   [`lets-rust-codigo/avancado/mod19`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod19).
3. Evolua o mesmo workspace no Módulo 02 e compare com
   [`lets-rust-codigo/avancado/mod20`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod20).
4. Construa o runtime e o servidor TCP no Módulo 03 e compare com
   [`lets-rust-codigo/avancado/mod21`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod21).
5. Troque o protocolo textual pelo binário no Módulo 04 e compare com os
   códigos em [`static/code/mod22`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22).
6. Torne o `armazem` durável no Módulo 05 e compare com os códigos em
   [`static/code/mod23`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod23)
   e com [`lets-rust-codigo/avancado/mod23`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod23).
7. Acompanhe as próximas ondas da trilha: o Módulo 06 entra com `unsafe`,
   memória e FFI.
