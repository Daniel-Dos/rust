---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: mini-executor com reactor `mio` e servidor TCP

<div className="row">
<div className="col">

**Objetivo:** evoluir o workspace `armazem` do Módulo 02 em quatro etapas
cumulativas: executor mínimo, reactor `mio` com timers, rede TCP e servidor
simples, e por fim conexões concorrentes com timeout, cancelamento e shutdown
gracioso.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco montando um mini-executor com um reactor mio conectado a um servidor TCP que atende conexões do armazém."
    caption="Quatro etapas cumulativas: cada uma compila e passa nos próprios testes."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [`Future`, `poll` e `Waker`](./1-future-poll-waker.md);
- [`Pin`, `Unpin` e combinadores seguros](./2-pin-unpin-combinadores.md);
- [Cancelamento, `Drop` e cancel-safety](./3-cancelamento-drop-cancel-safety.md);
- [Reactor com `mio` e timers](./4-reactor-mio-timers.md);
- [Runtime, Tokio e testes determinísticos](./5-runtime-tokio-testes.md).

Parta do workspace `armazem` terminado no Módulo 02 — com `armazem-core`,
`armazem-store`, `armazem-import` e `armazem-cli` — e adicione duas crates:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-runtime
cargo new --lib crates/armazem-server
```

O `armazem-server` tem biblioteca (`src/lib.rs`) e binário (`src/main.rs`);
crie o `main.rs` ao chegar no passo 3.

Substitua o `Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-import",
    "crates/armazem-cli",
    "crates/armazem-runtime",
    "crates/armazem-server",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"

[workspace.lints.rust]
dead_code = "allow"
unused_imports = "allow"
unused_variables = "allow"
```

A crate de runtime depende apenas de `mio`:

```toml showLineNumbers
[package]
name = "armazem-runtime"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
mio = { version = "1.2", features = ["net", "os-poll"] }
```

O servidor depende do core, do store e do runtime:

```toml showLineNumbers
[package]
name = "armazem-server"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
armazem-core = { path = "../armazem-core" }
armazem-runtime = { path = "../armazem-runtime" }
armazem-store = { path = "../armazem-store" }
```

O runtime do laboratório usa `std` + `mio`; `Tokio` fica fora das
dependências, apenas como comparação na Aula 5. As crates do Módulo 02 não
mudam de contrato.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. Os snippets de solução são os arquivos completos do workspace. A
referência final também está em
[`lets-rust-codigo/avancado/mod21`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod21)
para consulta ou para rodar direto.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-3" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Executor mínimo" default>

  **Objetivo:** construir um executor single-thread com fila de tarefas
  prontas, `Spawner` e `block_on`, ainda sem reactor.

  **Tarefas:**

  1. Crie a fila de prontas com `Arc<Mutex<FilaEstado>>`, guardando
     `VecDeque<usize>` e um `HashSet<usize>` para evitar IDs duplicados.
  2. Implemente `Wake` em um waker que enfileira o ID da tarefa; guarde o ID
     da raiz como `0`.
  3. Guarde os futures em
     `Rc<RefCell<HashMap<usize, Pin<Box<dyn Future<Output = ()>>>>>>`, com
     `Spawner` clonável que insere e enfileira.
  4. `block_on` enfileira a raiz, retira IDs da fila, polla a raiz ou retira o
     future do mapa antes do `poll` (e reinsere se ficar `Pending`).
  5. Quando a fila esvaziar, ceda a vez com `thread::yield_now` nesta etapa
     didática; no passo 2 esse ponto vira `Reator::processar`.
  6. Teste que uma tarefa agendada roda antes de a raiz terminar.

  :::tip[Dica]
  Retire o future do mapa antes de chamar `poll` e reinsira depois: assim um
  future pode chamar `Spawner::spawn` durante o próprio `poll` sem encontrar o
  `RefCell` emprestado. O waker só precisa do `Arc` da fila, que é `Send +
  Sync`; os futures continuam locais na thread do executor.
  :::

  Código inicial (`crates/armazem-runtime/src/executor.rs`, versão mínima):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-1-executor-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-1-executor-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  Cadastre `pub mod executor;` em `lib.rs` e rode o teste embutido na solução:

  ```bash showLineNumbers
  cargo test -p armazem-runtime --lib
  ```

  Saída esperada (resumo):

  ```text
  running 1 test
  test testes::root_e_tarefa_rodam ... ok

  test result: ok. 1 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Reactor e timers">

  **Objetivo:** adicionar `Relogio`, `Reactor` com `mio::Poll`, timers,
  `Sleep`, `Timeout`, `Selecionar` e integrar o `Executor` ao reactor.

  **Tarefas:**

  1. Implemente `clock.rs`: trait `Relogio`, `RelogioReal` e `RelogioManual`
     com `avancar` e `limitar_espera` devolvendo `Duration::ZERO`.
  2. Implemente `reactor.rs`:
     - `Poll`, `Events`, `mio::Waker` no `Token(0)`, gerador de tokens;
     - `registrar_fonte`/`deregistrar_fonte`, `registrar_io`/`remover_io` com
       `prontos_io` para não perder eventos edge-triggered;
     - heap `BinaryHeap<Reverse<(Instant, u64)>>`, mapa de wakers de timer e
       cancelamento preguiçoso;
     - `processar(timeout)` e `proximo_timeout()`;
     - `Sleep` (`Drop` cancela o timer), `Timeout<F>` e `Selecionar<A, B>` com
       `Pin<Box<_>>` e sem `unsafe`.
  3. Atualize `executor.rs`: troque o `yield_now` por
     `let timeout = self.reator.proximo_timeout(); self.reator.processar(timeout)?;`
     e faça o `WakeTarefa` chamar `reator.acordar()`.
  4. Crie os módulos `clock`, `executor`, `reactor` e `sinal` em `lib.rs`.
  5. Mova os testes do executor para `tests/executor.rs`; crie `tests/tempo.rs`
     para `Sleep`, `Timeout` e `Selecionar` com `RelogioManual`.

  :::tip[Dica]
  `Pin<Box<F>>` é `Unpin`, então `Timeout<F>` e `Selecionar<A, B>` podem ser
  projetados com `self.get_mut()` sem `unsafe`. O `Sleep` só registra o waker no
  primeiro `poll` pendente; o `Drop` remove o timer do mapa. Em `processar`,
  chame `waker.wake()` fora dos locks.
  :::

  Código inicial (`crates/armazem-runtime/src/clock.rs`):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-clock-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `clock.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-clock-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  Código inicial (`crates/armazem-runtime/src/reactor.rs`):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-reactor-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `reactor.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-reactor-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  <details>
  <summary>Solução de referência de `executor.rs` integrado ao reactor</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-executor-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  <details>
  <summary>Rascunho de `lib.rs` e testes de `executor` e `tempo`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-lib-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-executor-testes-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-2-tempo-testes-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-runtime
  ```

  Saída esperada (resumo):

  ```text
  Running tests/executor.rs
  running 5 tests
  test result: ok. 5 passed; 0 failed

  Running tests/tempo.rs
  running 4 tests
  test result: ok. 4 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-3" label="3 · Rede TCP e servidor">

  **Objetivo:** implementar `TcpListener`/`TcpStream` assíncronos e o servidor
  mínimo do `armazem`, atendendo uma conexão por vez.

  **Tarefas:**

  1. Em `net.rs`, implemente `TcpListener::vincular`, `endereco` e `aceitar`.
     Em `WouldBlock`, registre o waker, recheque e só então retorne `Pending`.
  2. Implemente `TcpStream::ler`, `escrever`, `escrever_tudo` e o `Drop` que
     deregistra a fonte e remove o waker do token.
  3. Crie `armazem-server/src/lib.rs` com `Config::parse` (`--endereco`,
     `--shards`, `--timeout-ms`), `ErroServidor` e `processar_comando` para o
     protocolo textual: `inserir`, `obter`, `remover`, `listar`, `saude` e
     `encerrar`.
  4. `executar_com` cria `Executor`, `ArmazemSharded`, listener e roda
     `block_on` aceitando **uma** conexão, acumulando bytes até `\n`,
     respondendo linha por linha e terminando em EOF ou `encerrar`.
  5. Trate `linha muito longa` (limite de 8 KiB) e erros de I/O fechando só a
     conexão.
  6. Crie `armazem-server/src/main.rs`: parse de argumentos, callback imprime
     `escutando=<endereco> shards=<n> timeout_ms=<n>`, e ao final imprime
     `shutdown: insercoes=... leituras=... remocoes=... erros=... importados=...`.

  :::tip[Dica]
  `TcpListener::accept` devolve um `mio::net::TcpStream` que ainda não está
  registrado no `Poll`; chame o helper `TcpStream::de_mio` que gera token e
  registra `READABLE | WRITABLE`. O `escrever_tudo` precisa lidar com escrita
  parcial: um `write` pode aceitar menos bytes que o buffer inteiro.
  :::

  Código inicial (`crates/armazem-runtime/src/net.rs`):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-3-net-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `net.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-3-net-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  Código inicial (`crates/armazem-server/src/lib.rs`, versão de uma conexão):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-3-server-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência do servidor de uma conexão</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-3-server-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  <details>
  <summary>Solução de referência de `armazem-server/src/main.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-3-main-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo check --workspace --all-targets
  cargo test -p armazem-server --lib
  ```

  Saída esperada (resumo):

  ```text
  running 2 tests
  test testes::config_padrao_e_validacao ... ok
  test testes::processar_comando_respeita_contrato_do_armazem ... ok

  test result: ok. 2 passed; 0 failed
  ```

  Também vale executar o binário e conectar com um cliente TCP simples para
  ver `inserir`, `obter` e `listar` respondendo; no passo 4 isso vira teste de
  integração automatizado.

  </TabItem>

  <TabItem value="passo-4" label="4 · Timeout, cancelamento e shutdown">

  **Objetivo:** transformar o servidor em conexões concorrentes com timeout por
  operação, cancelamento de conexões ociosas e shutdown gracioso.

  **Tarefas:**

  1. Implemente `sinal.rs`: `Sinal` clonável com `disparar`, `disparado` e
     `esperar` (future que checa o flag antes de guardar o waker).
  2. No servidor, crie `Sinal` e `Spawner`; o laço raiz corre
     `Reactor::selecionar(listener.aceitar(), shutdown.esperar())` e agenda
     cada conexão com `spawner.spawn`.
  3. Em `atender_conexao`, envolva leitura e escrita com
     `reator.timeout(timeout, ...)` e corra a leitura contra
     `shutdown.esperar()`; em `TempoEsgotado`, escreva `erro: timeout\n` e
     feche.
  4. Em `encerrar`, escreva `ok: encerrando\n` e só depois dispare o shutdown.
     O `Executor` dropa as demais tarefas, cancelando conexões ociosas e
     fechando seus sockets no `Drop`.
  5. Crie `armazem-server/tests/servidor.rs` com três testes:
     `servidor_atende_comandos_e_encerra`, `timeout_responde_e_fecha_conexao`
     e `encerrar_cancela_conexao_ociosa`.
  6. Rode a suíte inteira: as crates do Módulo 02 e os testes de runtime
     precisam continuar passando.

  :::tip[Dica]
  O `Sinal` olha o flag já disparado antes de guardar o `Waker` — isso evita o
  caso em que o `encerrar` acontece entre dois `poll`s. No teste de conexão
  ociosa, use `timeout` de servidor grande (por exemplo 60 s) para provar que a
  conexão foi fechada pelo shutdown, não pelo timeout. Não use `sleep` no
  teste: o cliente `stdio` do teste é a própria sincronização.
  :::

  Código inicial (`crates/armazem-runtime/src/sinal.rs`):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-4-sinal-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `sinal.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-4-sinal-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  Código inicial (`crates/armazem-server/src/lib.rs`, evolução para
  concorrência/timeout):

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-4-server-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência do servidor concorrente</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-4-server-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  <details>
  <summary>Solução de referência dos testes de integração TCP</summary>

  <InteractiveCodeSnippet
      src="code/mod21/lab/passo-4-servidor-testes-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo check --workspace --all-targets
  cargo test --workspace
  cargo test -p armazem-server --test servidor
  ```

  Saída esperada (resumo):

  ```text
  Running tests/tempo.rs
  running 4 tests
  test result: ok. 4 passed; 0 failed

  Running tests/executor.rs
  running 5 tests
  test result: ok. 5 passed; 0 failed

  Running tests/servidor.rs
  running 3 tests
  test servidor_atende_comandos_e_encerra ... ok
  test timeout_responde_e_fecha_conexao ... ok
  test encerrar_cancela_conexao_ociosa ... ok

  test result: ok. 3 passed; 0 failed
  ```

  Exemplo de sessão com o binário (porta efêmera escolhida pelo SO):

  ```bash showLineNumbers
  cargo run -q -p armazem-server -- --endereco 127.0.0.1:0 --shards 4 --timeout-ms 1000
  ```

  ```text
  escutando=127.0.0.1:45177 shards=4 timeout_ms=1000
  ```

  Em outro terminal, com um cliente TCP comum (`nc`, por exemplo), envie
  `inserir sku-1 abc`, `obter sku-1`, `listar` e `encerrar`; a sessão termina
  com:

  ```text
  shutdown: insercoes=1 leituras=1 remocoes=0 erros=0 importados=0
  ```

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] `cargo check --workspace --all-targets` passa sem erros;
- [ ] `cargo test --workspace` passa em todas as crates;
- [ ] `armazem-core`, `armazem-store` e `armazem-cli` preservam os contratos e
      testes do Módulo 02;
- [ ] `armazem-runtime` tem `Executor`, `Spawner`, `Reactor`, `Relogio`,
      `Sleep`, `Timeout`, `Selecionar`, `Sinal`, `TcpListener` e `TcpStream`;
- [ ] o executor não bloqueia em `poll` e acorda tasks via `Waker`/reactor;
- [ ] `pin!`/`Pin<Box<_>>` são usados sem `unsafe` nos combinadores;
- [ ] timers e `Timeout` são testados com `RelogioManual`, sem `sleep` real;
- [ ] `TcpListener`/`TcpStream` tratam `WouldBlock`, rechecam após registrar o
      waker e removem a fonte no `Drop`;
- [ ] o servidor atende comandos do `armazem` por TCP, responde
      `erro: timeout` em conexão ociosa e encerra conexões ociosas no
      shutdown;
- [ ] `cargo test -p armazem-server --test servidor` passa com os 3 testes de
      integração;
- [ ] o binário aceita `--endereco`, `--shards` e `--timeout-ms`, sai com
      código 2 para configuração inválida e 1 para falha de runtime.

## Desafio extra (opcional)

1. Adicione `JoinHandle<T>` ao `Executor`: `spawn_com_retorno` devolve um
   future que resolve com o resultado da tarefa; use-o para retornar a
   contagem de operações ao final do shutdown.
2. Limite o número de conexões simultâneas com um contador atômico/`Sinal`;
   quando o limite for atingido, responda `erro: sobrecarga` e feche a conexão
   em vez de aceitar mais uma task.
3. Troque `ArmazemSharded` por uma composição com o ator `Importador` no
   servidor e aceite um comando `importar`; reutilize o que o Módulo 02
   ensinou sobre fila limitada e confirme que o shutdown drena antes de sair.
4. Implemente um teste de `Selecionar` em que o perdedor tem `Drop` observável
   para provar que a corrida cancela o lado que não venceu.
5. Compare o mesmo servidor em `tokio` (`current_thread`) e registre em uma ADR
   0004 o que o runtime próprio revelou sobre `spawn_blocking`, `LocalSet` e
   drivers que a comparação com uma caixa-preta escondia.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
