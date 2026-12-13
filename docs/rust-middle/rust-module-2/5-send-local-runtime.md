---
sidebar_position: 5
sidebar_label: Send, futures locais e runtime manual
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# `Send`, futures locais e runtime manual

## Objetivo

Ao final desta aula, você será capaz de:

- dizer se um future é `Send` olhando o que vive entre os `await`s;
- corrigir o erro clássico do `MutexGuard` do `std` atravessando um `await`;
- rodar um future `!Send` com `LocalSet` e `spawn_local`;
- criar um runtime manual e chamar `block_on` no lugar certo.

## Um future é `Send` se tudo que vive entre `await`s for `Send`

O compilador transforma a `async fn` em uma máquina de estados. Em cada ponto
de suspensão, as variáveis vivas viram campos dessa máquina. Se algum campo não
é `Send`, o future inteiro deixa de ser:

```text
error: future cannot be sent between threads safely
note: future is not `Send` as this value is used across an await
note: `std::sync::MutexGuard<'_, i32>` is not `Send`
```

O caso clássico continua sendo o `MutexGuard` do `std`:

```rust showLineNumbers
use std::sync::Mutex;

async fn atualizar(mutex: &Mutex<i32>) {
    let guard = mutex.lock().unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(10)).await; // guard vivo!
    println!("{}", *guard);
}
```

Duas correções, com custos diferentes:

1. **solte o guard antes do `await`** (preferida): copie o valor, feche o escopo
   e faça o I/O depois. Menos contenção e future `Send`;
2. **troque para `tokio::sync::Mutex`**: o guard do Tokio é `Send` e pode
   atravessar `await`, mas segurar um lock durante I/O continua sendo caro.

O mesmo raciocínio vale para `Rc`, `RefCell`, `*mut T` e qualquer tipo sem
`Send`: se ele estiver vivo no `await`, o future não atravessa threads.

## Futures `!Send`: `LocalSet` e `spawn_local`

Nem todo future precisa cruzar threads. Um parser que usa `Rc` localmente, uma
API que exige `!Send` ou um trecho de single-thread podem rodar na thread atual
com `LocalSet`:

```rust showLineNumbers
let local = tokio::task::LocalSet::new();

local.run_until(async {
    tokio::task::spawn_local(async {
        // aqui pode usar Rc, RefCell e futures !Send
    })
    .await
    .unwrap();
})
.await;
```

Regras:

- `spawn_local` só existe dentro de um contexto `LocalSet`;
- o `LocalSet` não pode ser movido entre threads: use `current_thread` (ou rode
  o `LocalSet` inteiro em uma thread dedicada);
- nada de `tokio::spawn` para um future `!Send`: ele exige `Send + 'static`.

## Runtime manual: quando você não controla a `main`

`#[tokio::main]` é conveniente, mas nem sempre a `main` pode ser async: um
binário que só liga o Tokio em um trecho, um teste síncrono ou uma integração
com código que chama `fn main`. Nesses casos, construa o runtime:

```rust showLineNumbers
let runtime = tokio::runtime::Builder::new_current_thread()
    .enable_all() // habilita I/O, timers e sinais
    .build()
    .unwrap();

let valor = runtime.block_on(async { /* ... */ });
```

`block_on` bloqueia a thread atual até o future terminar. Duas armadilhas:

- chamar `block_on` **de dentro** de um contexto async gera panic
  (`Cannot start a runtime from within a runtime`): use `.await`;
- criar um runtime por requisição é caro: crie uma vez e compartilhe.

`Runtime::new()` é o atalho para o runtime multi-thread; `Builder` é o caminho
quando você precisa escolher flavor, worker threads ou recursos habilitados.

## Exemplo 1: future local com `LocalSet`

<InteractiveCodeSnippet
    src="code/mod12/local-futures.rs"
    allowExecute={true}
    allowEdit={true} />

```text
task local: 110
original: 100
```

O `Rc` é compartilhado entre a `main` e a task local sem `Arc`, porque tudo roda
na mesma thread. Se você trocar `spawn_local` por `tokio::spawn`, o compilador
recusa: `Rc<i32>` não é `Send`.

## Exemplo 2: runtime construído na mão

<InteractiveCodeSnippet
    src="code/mod12/runtime-manual.rs"
    allowExecute={true}
    allowEdit={true} />

```text
runtime manual: pronto
```

O programa é síncrono por fora e assíncrono por dentro. O `enable_all()` é
obrigatório para timers e I/O; sem ele, `sleep` entra em panic por falta de
driver de tempo.

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| `MutexGuard` do `std` no `await` | future `!Send`; `spawn` recusa | solte o guard ou use `tokio::sync::Mutex` |
| `Rc`/`RefCell` em `tokio::spawn` | E0277 `Send` | `LocalSet` + `spawn_local`, ou `Arc`/`Mutex` |
| `spawn_local` fora do `LocalSet` | panic em runtime | execute dentro de `run_until` |
| `LocalSet` movido de thread | panic ou comportamento indefinido | mantenha no `current_thread` |
| `block_on` dentro de async | panic `Cannot start a runtime...` | use `.await` |
| Runtime novo por operação | custo e threads sobrando | crie uma vez |
| `Builder` sem `enable_all` | `sleep`/I/O entram em panic | habilite os recursos |

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo, representando o compilador barrando futures que não podem cruzar threads."
    caption="`Send` é verificado no future inteiro, não só no tipo de retorno."
    size="medium"
/>

</div>
</div>

## Resumo

- Um future é `Send` quando todos os valores vivos entre `await`s são `Send`.
- O `MutexGuard` do `std` não atravessa `await`; solte o guard ou use o `Mutex`
  do Tokio.
- Futures `!Send` rodam com `LocalSet`/`spawn_local`, sempre na mesma thread.
- `Runtime::new`/`Builder` + `block_on` ligam o Tokio em código síncrono; nunca
  aninhe runtimes.

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="5-send-local-runtime"
/>

Hora de juntar tudo no [Laboratório: `importador-async`](./6-laboratorio.md).
