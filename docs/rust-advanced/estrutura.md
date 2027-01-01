---
sidebar_position: 1
sidebar_label: Estrutura da trilha
---

# Trilha avançada

A trilha avançada é para quem já domina a linguagem e quer projetar e operar
sistemas Rust de verdade: arquitetura e APIs, concorrência de baixo nível,
internals de `async`, redes, persistência com WAL, `unsafe` e FFI, performance
data-oriented, sistemas distribuídos e observabilidade. São **10 módulos**
(`mod19` a `mod28` em `static/code/`); os Módulos 01 a 10 estão publicados e
a trilha avançada está completa.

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
6. **Módulo 06: `unsafe`, memória e FFI**, disponível (veja o
   [índice do módulo](./rust-module-6/index.md)): contratos de `unsafe` e UB,
   `MaybeUninit`/`ManuallyDrop`, layout com `repr(C)`, abstrações seguras e
   auditoria de `Send`/`Sync`, FFI com C via `cc`, ownership na travessia,
   callbacks com `catch_unwind` e `mmap` com `memmap2`.
7. **Módulo 07: Performance de baixo nível e data-oriented design**, disponível
   (veja o [índice do módulo](./rust-module-7/index.md)): cache lines, AoS
   versus SoA, padding, false sharing, arenas, `Bytes`/`Cow`/`SmallVec`,
   parsing zero-copy com `memchr`, SIMD com detecção em runtime e fallback,
   PGO, BOLT, cachegrind e laboratório do `armazem-fast` com medição contra
   baseline.
8. **Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência)**,
   disponível (veja o [índice do módulo](./rust-module-8/index.md)): timeout,
   retry idempotente, jitter, circuit breaker, relógios Lamport/HLC,
   linearizabilidade, consistência, CAP, quórum, leases, fencing e testes
   determinísticos com injeção de falhas.
9. **Módulo 09: Sistemas distribuídos II (replicação, consenso e
   rebalanceamento)**, disponível (veja o
   [índice do módulo](./rust-module-9/index.md)): líder-seguidor, log de
   replicação, `commit_index` e `applied_index`, Raft com termos/eleição/commit,
   snapshot, recuperação, compactação, consistent hashing, nós virtuais,
   migração e operação de membros.
10. **Módulo 10: Observabilidade, operação e caos**, disponível (veja o
    [índice do módulo](./rust-module-10/index.md)): traces e contexto W3C,
    métricas e histogramas, cardinalidade, RED/USE, SLI/SLO, burn rate, logs
    correlacionados, auditoria, feature flags, readiness/liveness,
    degradação, carga, runbooks, experimentos de caos e postmortem.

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
7. Encapsule `unsafe`, atravesse a FFI com C e leia por `mmap` no Módulo 06
   e compare com os códigos em
   [`static/code/mod24`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24)
   e com [`lets-rust-codigo/avancado/mod24`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod24).
8. Otimize o caminho quente do `armazem` no Módulo 07 e compare com os códigos
   em
   [`static/code/mod25`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25)
   e com
   [`lets-rust-codigo/avancado/mod25`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod25).
9. Construa o cluster simulado no Módulo 08 e compare com os códigos em
   [`static/code/mod26`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26)
   e com
   [`lets-rust-codigo/avancado/mod26`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod26).
10. Construa o cluster replicado no Módulo 09 e compare com os códigos em
    [`static/code/mod27`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27)
    e com
    [`lets-rust-codigo/avancado/mod27`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod27).

11. Instrumente, opere e teste o caos no Módulo 10 e compare com os códigos em
    [`static/code/mod28`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28)
    e com
    [`lets-rust-codigo/avancado/mod28`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod28).

A trilha avançada está completa. O
[projeto final opcional](./projeto-final.md) integra todas as peças em um único
serviço `armazem`, com CLI e servidor compartilhando a mesma camada de
aplicação, cluster TCP e observabilidade no caminho real.
