---
sidebar_position: 0
sidebar_label: Internals de async
pagination_label: 'Trilha avançada: Módulo 03'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Internals de `async`: `Future`, `Pin`, runtime e reactor

O Módulo 02 deixou o `armazem` com sharding, métricas atômicas e um ator de
importação. A CLI continua síncrona e tudo roda em threads do sistema. Agora o
problema muda de eixo: como um runtime executa futures, acorda tarefas quando
um socket ou um timer fica pronto e cancela trabalho sem vazar recurso?

O Módulo 03 abre a caixa-preta que o Tokio escondia. Você vai escrever um
executor single-thread, um reactor `mio`, `Sleep`/`Timeout`/`Selecionar`,
`Pin`/`Unpin` e um servidor TCP concorrente do `armazem`, tudo sem depender de
Tokio no laboratório.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="corrida"
    alt="Ferris em uma pista com várias tarefas, timers e sockets ligados por setas a um laço central, representando o runtime assíncrono."
    caption="Async é uma máquina de estados dirigida por eventos: `poll`, `Waker`, reactor e timers trabalhando juntos."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/avancado/mod21`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod21)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- implementar e explicar `Future::poll`, `Context`, `Waker` e um executor
  mínimo com fila de tarefas e `block_on`;
- usar `Pin`/`Unpin` para fixar futures e escrever combinadores seguros sem
  `unsafe`;
- entender cancelamento como `Drop`, diferenciar operações cancel-safe e usar
  `Timeout`/`Selecionar`;
- construir um reactor com `mio::Poll`, `Registry`, `Token`, `Interest` e
  `mio::Waker`, integrando timers com heap de deadlines;
- explicar como o Tokio organiza `current_thread`/`multi_thread`, I/O driver,
  time driver e blocking pool, e escrever o teste equivalente com
  `#[tokio::test(start_paused = true)]` e `spawn_blocking`;
- testar timeout, cancelamento e shutdown de forma determinística, sem
  `sleep` real para ordenar eventos.

## Aulas

1. [`Future`, `poll` e `Waker`](./1-future-poll-waker.md): trait `Future`,
   future manual, contrato do `Waker` e executor mínimo com fila e
   `block_on`.
2. [`Pin`, `Unpin` e combinadores seguros](./2-pin-unpin-combinadores.md):
   auto-referências de futures `async`, `Pin<Box<_>>`, `pin!`, `Unpin` e o
   combinador `Par` sem `unsafe`.
3. [Cancelamento, `Drop` e cancel-safety](./3-cancelamento-drop-cancel-safety.md):
   cancelar é dropar; `select`/`Timeout`, buffers parciais e testes de
   cancelamento; timeout e shutdown no servidor.
4. [Reactor com `mio` e timers](./4-reactor-mio-timers.md): readiness,
   `mio::Poll`, tokens, edge-triggered com rechecagem, heap de timers e
   `Sleep`/`Timeout`.
5. [Runtime, Tokio e testes determinísticos](./5-runtime-tokio-testes.md):
   anatomia de um runtime, como o Tokio organiza drivers e blocking pool,
   poll manual, `RelogioManual` e o mesmo teste em Tokio com tempo pausado.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas
   com executor, reactor, servidor TCP e shutdown concorrente.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 02 assim:

- `armazem-core`: `Chave`, `Valor`, erros, `Metricas` e `trait Armazem`;
- `armazem-store`: `ArmazemSharded` com hash estável e lock por shard;
- `armazem-import`: ator com fila limitada e backpressure;
- `armazem-cli`: comandos por stdin, shards, capacidade, importação e
  métricas;
- testes de contrato, concorrência e `loom`.

No Módulo 03 ele ganha:

1. **`armazem-runtime`**: `Executor` single-thread com `Spawner` e
   `block_on`, `Reactor` com `mio`, `Relogio` real/manual, `Sleep`, `Timeout`,
   `Selecionar`, `Sinal`, `TcpListener` e `TcpStream` assíncronos;
2. **`armazem-server`**: binário e biblioteca com servidor TCP concorrente,
   protocolo textual temporário (`inserir`, `obter`, `remover`, `listar`,
   `saude`, `encerrar`), timeout de ociosidade e shutdown que cancela
   conexões;
3. **testes determinísticos**: `tests/tempo.rs` com `RelogioManual`,
   `tests/executor.rs`, `tests/servidor.rs` (comandos, timeout e conexão
   ociosa cancelada);
4. **evolução preservada**: `armazem-core`, `armazem-store` e `armazem-cli`
   continuam com o mesmo contrato e os mesmos testes do Módulo 02.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 03
    accDescr: O armazem do Modulo 02 tinha core, store, import e CLI. No Modulo 03 ganha armazem-runtime com executor e reactor e armazem-server com servidor TCP; o servidor usa core, store e runtime.
    M2["Módulo 02<br/>core + sharded + import + CLI"] --> RT["armazem-runtime<br/>Executor + Reactor + net"]
    M2 --> CORE["armazem-core<br/>inalterado"]
    M2 --> STORE["armazem-store<br/>inalterado"]
    RT --> SRC["armazem-server<br/>TCP + timeout + shutdown"]
    CORE --> SRC
    STORE --> SRC
```

Os módulos seguintes continuam a partir daqui: o Módulo 04 troca o protocolo
textual por um protocolo binário versionado sobre TCP; o Módulo 05 traz WAL e
`fsync`; o Módulo 06 aprofunda `unsafe`, memória e FFI; performance, sistemas
distribuídos e observabilidade fecham a trilha.

## Infraestrutura local

O runtime do laboratório usa `std` e `mio`; o Tokio **não** é dependência do
projeto; aparece apenas na Aula 5 como comparação arquitetural. A crate de
runtime usa:

```toml showLineNumbers
[dependencies]
mio = { version = "1.2", features = ["net", "os-poll"] }
```

O workspace final mantém as crates do Módulo 02 e acrescenta
`armazem-runtime` e `armazem-server`:

```toml showLineNumbers
[workspace]
members = [
    "aulas",
    "armazem/crates/armazem-core",
    "armazem/crates/armazem-store",
    "armazem/crates/armazem-import",
    "armazem/crates/armazem-cli",
    "armazem/crates/armazem-runtime",
    "armazem/crates/armazem-server",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"
```

Os exemplos de rede usam `127.0.0.1:0` (porta efêmera) e os testes de tempo
usam `RelogioManual`; nada depende de Docker, Postgres, RabbitMQ ou rede
externa.

## Pré-requisitos

Conclua a [trilha básica](../../rust-basic/estrutura.md), a
[trilha intermediária](../../rust-middle/estrutura.md) e os módulos
[01](../rust-module-1/index.md) e [02](../rust-module-2/index.md) da trilha
avançada. Este módulo assume `Future`/`async`/`await` do intermediário,
threads, canais, atores e testes do Módulo 02. O foco agora é **como o runtime
funciona por dentro**, não repetir a sintaxe de `async`.

## Como usar os códigos

Cada pasta `avancado/modNN` do `lets-rust-codigo` é um workspace Cargo
independente que espelha os snippets de `static/code/` do site:

```bash showLineNumbers
git clone https://github.com/Daniel-Dos/lets-rust-codigo
cd lets-rust-codigo/avancado/mod21
cargo run -q -p mod21-aulas --bin aula-future-manual
cargo run -q -p mod21-aulas --bin aula-reactor-mio
cargo test -p mod21-aulas --test teste_deterministico
```

O laboratório deste módulo também existe lá em estado final compilável:

```bash showLineNumbers
cd avancado/mod21
cargo check --workspace --all-targets
cargo test --workspace
```

## Dependências do módulo

- Runtime do laboratório: `std` + `mio = "1.2"` (`net`, `os-poll`).
- Snippets de `Future`/`Pin`/cancelamento: apenas `std`.
- `aulas` depende de `mio` apenas para `reactor-mio.rs`.
- `Tokio` não entra nas dependências do runtime do `armazem`; a Aula 5 traz
  `tokio-runtime.rs` (`rt`, `time`, `net`, `io-util`) e `tokio-testes.rs`
  (`macros`, `rt`, `time`, `test-util`), este como dev-dependency de `aulas`.

## Estado do `armazem` ao final deste módulo

O workspace compila com sete crates e a suíte cobre executor, tempo
determinístico, servidor TCP e todos os testes herdados do Módulo 02. Um
exemplo de sessão com o servidor em porta efêmera:

```bash showLineNumbers
cd avancado/mod21
cargo run -q -p armazem-server -- --endereco 127.0.0.1:0 --shards 4 --timeout-ms 1000
```

```text
escutando=127.0.0.1:45177 shards=4 timeout_ms=1000
```

Conectando com um cliente TCP e enviando `inserir sku-1 abc`, `obter sku-1`,
`listar` e `encerrar`, a sessão responde:

```text
ok: inserido sku-1 (3 bytes)
ok: sku-1=abc
ok: [sku-1]
ok: encerrando
shutdown: insercoes=1 leituras=1 remocoes=0 erros=0 importados=0
```

A porta é escolhida pelo sistema operacional quando se usa `:0`; no exemplo
acima ela aparece como `45177`. Uma conexão que não envia nada recebe
`erro: timeout` depois de `timeout_ms`; um `encerrar` em outra conexão fecha
as conexões ociosas ao derrubar o `Executor`.

O [Módulo 04](../conteudo.md) parte deste servidor e troca o protocolo textual
por um protocolo binário versionado com framing, `GET`/`PUT`/`DELETE`/`SCAN`,
partial read/write e backpressure.

## Referências oficiais consultadas

- [The Rust Programming Language, capítulo 17: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html);
- [`std::future::Future`](https://doc.rust-lang.org/stable/std/future/trait.Future.html), [`std::task::{Context, Poll, Waker, Wake}`](https://doc.rust-lang.org/stable/std/task/index.html) e [`std::future::poll_fn`](https://doc.rust-lang.org/stable/std/future/fn.poll_fn.html);
- [`std::pin::Pin`](https://doc.rust-lang.org/stable/std/pin/struct.Pin.html), [`std::pin::pin!`](https://doc.rust-lang.org/stable/std/pin/macro.pin.html) e [`std::marker::PhantomPinned`](https://doc.rust-lang.org/stable/std/marker/struct.PhantomPinned.html);
- documentação do crate [`mio`](https://docs.rs/mio/latest/mio/) (`Poll`, `Registry`, `Events`, `Token`, `Interest`, `Waker`);
- documentação do Tokio sobre [runtime](https://docs.rs/tokio/latest/tokio/runtime/index.html) e [`spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html);
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) para conferir compatibilidade com edition 2024.

## O que vem depois

Veja também a [ementa completa](../conteudo.md), a
[estrutura da trilha](../estrutura.md) e os módulos
[01](../rust-module-1/index.md) e [02](../rust-module-2/index.md). Comece pela
[Aula 1: `Future`, `poll` e `Waker`](./1-future-poll-waker.md).
