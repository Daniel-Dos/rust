---
sidebar_position: 1
sidebar_label: Async/await e Tokio
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `async`/`await` e Tokio

Um servidor HTTP passa a maior parte do tempo esperando: rede, disco, banco.
Criar uma thread do sistema operacional para cada espera custa memória e troca
de contexto. Rust resolve isso com `async`: você escreve código sequencial, mas
o runtime executa milhares de tarefas em poucas threads.

## Objetivo

Ao final desta aula, você será capaz de:

- explicar por que um `Future` é lazy;
- reconhecer o papel do runtime e de `#[tokio::main]`;
- criar tarefas com `tokio::spawn` e aguardar com `join!`;
- escolher o primeiro future que termina com `select!`;
- aplicar `timeout` e mover trabalho bloqueante para `spawn_blocking`;
- identificar valores que não podem atravessar um `await` por não serem `Send`.

## `async` não é uma thread

Em Java ou Go, você costuma associar concorrência a uma thread ou goroutine. Em
Rust, `async fn` devolve um valor que implementa `Future`. Ele descreve trabalho,
mas não executa nada sozinho.

```rust showLineNumbers
async fn buscar() -> String {
    "resultado".to_owned()
}

fn main() {
    let futuro = buscar();
    // Nada foi executado. O future só roda quando alguém o poll.
    drop(futuro);
}
```

O compilador transforma o corpo de uma `async fn` em uma máquina de estados.
Cada `await` é um ponto onde a execução pode ser suspensa e retomada depois. Por
isso o future é **lazy**: criar não é executar.

- **Go:** `go f()` cria uma goroutine para executar `f`.
- **Java:** `CompletableFuture.supplyAsync(f)` submete `f` a um executor.
- **Rust:** `let futuro = f();` devolve um future; nada executa até o primeiro
  `poll`.

A diferença é quando o trabalho começa: em Go e Java, ele é entregue ao runtime
na criação ou na submissão; em Rust, `f()` só descreve o future, e o `poll` do
runtime decide quando ele avança.

## O runtime

Alguém precisa dirigir os futures: verificar se podem progredir, registrar
wakers e acordar a tarefa quando o I/O estiver pronto. Esse alguém é o runtime.
O Tokio é o runtime mais usado no ecossistema.

Em Go, o scheduler vem embutido no binário. Em Java, você escolhe um
`Executor` ou usa threads virtuais. Em Rust, o runtime não faz parte da
biblioteca padrão: você escolhe um crate, e `#[tokio::main]` é o atalho para
ligar o Tokio.

`#[tokio::main]` transforma uma `async fn main` em uma `fn main` comum que cria
o runtime e chama `block_on`:

```rust showLineNumbers
#[tokio::main]
async fn main() {
    let valor = buscar().await;
    println!("{valor}");
}
```

O atributo usa o runtime multi-thread por padrão. Para testes e cenários de
thread única, `#[tokio::main(flavor = "current_thread")]` reduz o custo e
facilita o determinismo.

:::info[Runtime não é opcional]
Chamar uma função do Tokio fora de um runtime gera um panic parecido com
`there is no reactor running, must be called from the context of a Tokio 1.x
runtime`. Criar o runtime com `Runtime::new()` ou usar `#[tokio::main]` resolve.
:::

## Executando e combinando tarefas

O exemplo abaixo mostra a diferença entre esperar em sequência e esperar em
paralelo, além de `spawn`, `timeout`, `select!` e `spawn_blocking`.

<InteractiveCodeSnippet
    src="code/mod10/tokio-basico.rs"
    allowExecute={true}
    allowEdit={true} />

Repare em cada peça:

- `join!(a, b)` polla os dois futures ao mesmo tempo e devolve uma tupla com os
  resultados. `try_join!` faz o mesmo, mas curto-circuita no primeiro `Err`.
- `tokio::spawn` cria uma tarefa independente. O future precisa ser
  `Send + 'static`, porque pode rodar em outra thread e sobreviver ao escopo
  atual. O `await` no `JoinHandle` devolve `Result<T, JoinError>`.
- `timeout` devolve `Ok(valor)` se o future terminar a tempo e `Err(Elapsed)`
  caso contrário. O future cancelado é descartado.
- `select!` espera o primeiro branch que termina e cancela os demais. Isso é
  útil para corrida entre um sinal e um timer, mas exige cuidado: nem todo
  future é seguro para cancelamento.
- `spawn_blocking` move trabalho bloqueante para a thread pool do Tokio. Use
  para CPU pesada, `std::fs`, bibliotecas síncronas e chamadas que não têm
  versão async.

O `unwrap()` nos `JoinHandle` é aceitável neste exemplo porque uma falha da
tarefa deve interromper a demonstração. Em produção, trate o `JoinError` e
decida entre logar, repetir ou responder 500.

:::warning[Não bloqueie o executor]
`std::thread::sleep`, leitura de arquivo síncrona e cálculo pesado dentro de um
handler async travam uma worker thread. Um `sleep` de 1 segundo em um handler
pode impedir centenas de outras tarefas de progredir. Use `tokio::time::sleep`,
`tokio::fs` ou `spawn_blocking`.
:::

## `Send` entre `await`

Um future só pode ser enviado entre threads se todos os valores vivos em um
ponto de suspensão forem `Send`. O erro clássico é manter um `MutexGuard` da
biblioteca padrão durante um `await`:

```rust showLineNumbers
use std::sync::Mutex;

async fn atualizar(mutex: &Mutex<i32>) {
    let guard = mutex.lock().unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    println!("{}", *guard);
}
```

O compilador recusa com uma mensagem próxima de:

```text
error: future cannot be sent between threads safely
note: future is not `Send` as this value is used across an await
note: `std::sync::MutexGuard<'_, i32>` is not `Send`
```

Em Java e Go, segurar um lock através de uma suspensão é permitido pelo
compilador; o risco fica com a disciplina e os testes. Em Rust, o bound `Send`
transforma esse risco em erro de compilação.

Duas correções:

1. solte o guard antes do `await`, limitando o escopo;
2. troque por `tokio::sync::Mutex`, cujo guard é `Send`.

A primeira opção costuma ser melhor: segurar um lock durante I/O aumenta a
contenção. A segunda só é necessária quando o lock precisa atravessar o
`await`.

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Esquecer `.await` | o future não executa; o compilador avisa que ele deve ser usado | adicione `.await` |
| `spawn` com empréstimo | `'static` requerido | mova os dados para dentro ou use `Arc` |
| `block_on` dentro de async | panic `Cannot start a runtime from within a runtime` | use `.await` |
| `std::thread::sleep` no handler | worker thread bloqueada | `tokio::time::sleep` |
| Guard de `std::sync::Mutex` no `await` | future não é `Send` | limite o escopo ou use `tokio::sync::Mutex` |
| `select!` com operação não cancelável | perda de dados ao cancelar | confira a documentação do future |

## Resumo

- `async fn` devolve um `Future` lazy; nada roda até o runtime poll.
- `#[tokio::main]` cria o runtime e executa a `main` async.
- `spawn` cria tarefas `Send + 'static`; `join!` espera todas; `select!` espera
  a primeira.
- `timeout` limita a espera; `spawn_blocking` isola trabalho bloqueante.
- Um future só é `Send` se todos os valores vivos entre `await`s forem `Send`.
- Não bloqueie o executor com chamadas síncronas demais.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="1-async-tokio"
/>

Na próxima aula você coloca esses futures dentro de um servidor HTTP:
[HTTP com `axum`](./2-axum-http.md).
