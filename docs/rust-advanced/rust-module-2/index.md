---
sidebar_position: 0
sidebar_label: Concorrência avançada
pagination_label: 'Trilha avançada: Módulo 02'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Concorrência avançada: memória, lock-free e atores

No Módulo 01 o `armazem` ganhou um workspace, uma porta validada e uma CLI que
encerra de forma graciosa. Por dentro, porém, tudo passava por um único
`Arc<Mutex<BTreeMap<...>>>`: simples, correto e com um ponto de contenção. Agora
o problema muda de escala — como manter o mesmo contrato enquanto o estado é
particionado, os contadores viram atômicos e a importação passa por uma fila
limitada?

O Módulo 02 parte exatamente do workspace anterior e o evolui sem quebrar a
porta `Armazem`: shards com lock próprio, métricas atômicas, uma crate nova para
o ator de importação, backpressure explícita e testes com `loom` e estresse.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="corrida"
    alt="Ferris correndo em várias raias paralelas com bandeiras de sincronização, representando threads que coordenam acesso a shards, contadores e filas."
    caption="Concorrência avançada é decidir quem pode ver o quê, quando e a que custo."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/avancado/mod20`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod20)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar `happens-before`, data race e escolher `Ordering` conforme a
  publicação de dados, sem usar `SeqCst` como reflexo;
- escrever e revisar atualizações com CAS, reconhecer ABA e implementar um
  spinlock mínimo com o contrato de guard;
- comparar filas limitadas e estruturas lock-free, usando `sync_channel`,
  `crossbeam-queue`, `flume` e `arc_swap` pelo problema que resolvem;
- particionar o store por shard preservando o contrato da porta e lidar com
  contenção de lock e de cache;
- evoluir o ator de importação com fila limitada, confirmação, backpressure e
  dreno no shutdown;
- testar concorrência com invariantes de estresse e modelos determinísticos
  com `loom`, conhecendo os limites das ferramentas.

## Aulas

1. [Modelo de memória e `Ordering`](./1-modelo-memoria-ordering.md):
   happens-before, data race, as cinco ordens e o padrão `Release`/`Acquire`
   para publicar dados; contadores `Relaxed` no `armazem`.
2. [Atomics, CAS, ABA e spinlock](./2-atomics-cas-aba-spinlock.md): `fetch_*`,
   `try_update`, `compare_exchange_weak`, versão + índice contra ABA, spinlock
   com `UnsafeCell` e quando não usar.
3. [Estruturas lock-free e filas limitadas](./3-lock-free-filas-limitadas.md):
   progresso, linearizabilidade, backpressure, `sync_channel`, `ArrayQueue`,
   `flume`, `arc_swap` e o ator de importação do `armazem`.
4. [Sharding, atores e contenção](./4-sharding-atores-contencao.md): hash
   estável, lock por shard, limite de `listar`, false sharing, confirmação e
   dreno no ator, supervisão do worker.
5. [Testes de concorrência com `loom` e estresse](./5-testes-concorrencia-loom-estresse.md):
   `Barrier` e invariantes, modelo determinístico, limites do `loom` e suíte
   final do projeto.
6. [Laboratório](./6-laboratorio.md) (opcional): evoluir o `armazem` em quatro
   etapas cumulativas com shards, métricas, ator de importação e testes.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 01 assim:

- `armazem-core`: `Chave`, `Valor`, erros e `trait Armazem: Send + Sync`;
- `armazem-store`: `Memoria` com `Arc<Mutex<BTreeMap<...>>>`;
- `armazem-cli`: configuração validada, comandos por stdin, prontidão,
  encerramento gracioso e códigos de saída.

No Módulo 02 ele ganha:

1. **métricas atômicas** em `armazem-core`, com handle clonável e snapshot
   imutável;
2. **`ArmazemSharded`** em `armazem-store`: hash FNV-1a, um `Mutex` por shard,
   contadores atualizados em cada operação e `listar` ordenado entre shards;
3. **`armazem-import`**: ator com fila limitada, confirmação por item,
   `Sobrecarga` quando a fila cheia e dreno no encerramento;
4. **CLI atualizada**: `--shards`, `--capacidade`, comandos `importar` e
   `metricas`, preservando os comandos e saídas do Módulo 01;
5. **testes de concorrência**: estresse com `Barrier`, modelo `loom` e
   backpressure determinística do importador.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 02
    accDescr: O armazem do Modulo 01 tinha core, store e CLI. No Modulo 02 ganha metricas no core, sharding no store, uma crate de importacao com ator e testes de concorrencia na CLI e no store.
    M1["Módulo 01<br/>Memoria + Mutex único"] --> CORE["armazem-core<br/>+ Metricas e erros"]
    M1 --> STORE["armazem-store<br/>ArmazemSharded"]
    M1 --> CLI["armazem-cli<br/>--shards, --capacidade, importar, metricas"]
    CORE --> STORE
    CORE --> IMPORT["armazem-import<br/>ator + fila limitada"]
    IMPORT --> CLI
    STORE --> CLI
```

Os módulos seguintes continuam a partir daqui: o
[Módulo 03](../rust-module-3/index.md) explica `Future`, `Pin` e runtime; o
Módulo 04 monta o protocolo binário sobre TCP; o Módulo 05
traz WAL e `fsync`; o Módulo 06 aprofunda `unsafe`, memória e FFI; os módulos de
performance, sistemas distribuídos e observabilidade fecham a trilha.

## Infraestrutura local

Os exemplos das aulas usam `std`; dois snippets ilustram crates externas:

- `fila-crossbeam.rs` usa `crossbeam-queue = "0.3"`;
- `loom-modelo.rs` é um teste com `loom = "0.7"` em `[dev-dependencies]`.

O runtime do laboratório continua usando apenas `std` e as crates do workspace.
Para acompanhar o laboratório, parta do `armazem` do Módulo 01 e adicione a
crate de importação:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-import
```

O workspace final tem quatro crates de projeto e `aulas` no repositório de
códigos:

```toml showLineNumbers
[workspace]
members = [
    "aulas",
    "armazem/crates/armazem-core",
    "armazem/crates/armazem-store",
    "armazem/crates/armazem-import",
    "armazem/crates/armazem-cli",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"
```

No laboratório, `armazem-import` depende só de `armazem-core`; a CLI é quem
compõe as três peças. O `armazem-store` usa `loom` apenas como dependência de
teste.

## Pré-requisitos

Conclua a [trilha básica](../../rust-basic/estrutura.md), a
[trilha intermediária](../../rust-middle/estrutura.md) e o
[Módulo 01 da trilha avançada](../rust-module-1/index.md). Este módulo assume
`Send`/`Sync`, `Arc<Mutex<_>>`, canais, atores com comandos, supervisão básica
e operação com shutdown que você já aplicou no Módulo 01. O foco agora é o que
acontece **dentro** da concorrência: ordem de memória, CAS, filas, sharding e
testes determinísticos.

## Como usar os códigos

Cada pasta `avancado/modNN` do `lets-rust-codigo` é um workspace Cargo
independente que espelha os snippets de `static/code/` do site:

```bash showLineNumbers
git clone https://github.com/Daniel-Dos/lets-rust-codigo
cd lets-rust-codigo/avancado/mod20
cargo run -q -p mod20-aulas --bin aula-ordering-release-acquire
cargo run -q -p mod20-aulas --bin aula-sharding
cargo test -p mod20-aulas --test loom_modelo --release
```

O laboratório deste módulo também existe lá em estado final compilável:

```bash showLineNumbers
cd avancado/mod20
cargo check --workspace --all-targets
cargo test --workspace
```

## Estado do `armazem` ao final deste módulo

O workspace compila com quatro crates e a CLI atende os comandos do Módulo 01
mais `importar` e `metricas`:

```bash showLineNumbers
cd avancado/mod20
printf 'inserir sku-2 defg\ninserir sku-1 abc\nobter sku-1\nlistar\nremover sku-2\nsaude\nimportar sku-3 xyz\nobter sku-3\nmetricas\nencerrar\n' \
  | cargo run -q -p armazem-cli -- --shards 4 --capacidade 2
```

Saída esperada:

```text
pronto=true modo=memoria prefixo=sku-
ok: inserido sku-2 (4 bytes)
ok: inserido sku-1 (3 bytes)
ok: sku-1=abc
ok: [sku-1, sku-2]
ok: removido sku-2 (4 bytes)
ok: pronto=true operações=6 erros=0
ok: importado sku-3 (3 bytes)
ok: sku-3=xyz
ok: shards=4 capacidade=2 insercoes=3 leituras=2 remocoes=1 erros=0 importados=1
encerrando: 9 operações, 0 erros
shutdown: encerrado=true operações=9 erros=0
```

O [Módulo 03](../rust-module-3/index.md) parte exatamente deste workspace e
troca o modelo `async` do Tokio por um runtime próprio: `Future::poll`,
`Waker`, `Pin`, um reactor `mio` e um servidor TCP concorrente. A porta
`Armazem` e os comandos da CLI continuam sendo o contrato que os módulos
seguintes preservam.

## Referências oficiais consultadas

- [The Rust Programming Language, capítulo 16 — Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html);
- [`std::sync::atomic::Ordering`](https://doc.rust-lang.org/stable/std/sync/atomic/enum.Ordering.html) e documentação de `std::sync::atomic`;
- [`std::sync::mpsc::sync_channel`](https://doc.rust-lang.org/stable/std/sync/mpsc/fn.sync_channel.html);
- [`crossbeam_queue::ArrayQueue`](https://docs.rs/crossbeam-queue/latest/crossbeam_queue/struct.ArrayQueue.html);
- documentação do crate [`loom`](https://docs.rs/loom/latest/loom/);
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) para conferir que os exemplos são compatíveis com edition 2024.

## O que vem depois

Veja também a [ementa completa](../conteudo.md), a
[estrutura da trilha](../estrutura.md) e o
[Módulo 01](../rust-module-1/index.md) para revisar o ponto de partida. Comece
pela [Aula 1: Modelo de memória e `Ordering`](./1-modelo-memoria-ordering.md).
