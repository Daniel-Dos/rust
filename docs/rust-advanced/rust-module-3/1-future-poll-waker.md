---
sidebar_position: 1
sidebar_label: 1. Future, poll e Waker
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `Future`, `poll` e `Waker`

## Objetivo

- ler e escrever o trait `std::future::Future` na mão;
- explicar por que um future é uma máquina de estados preguiçosa;
- usar `Context` e `Waker` para combinar “ainda não” com “me chame de novo”;
- construir um executor mínimo com fila de tarefas prontas e `block_on`;
- reconhecer o que o `Waker` pode e não pode fazer.

<LessonFigure
    name="corrida"
    alt="Ferris em uma pista de corrida recebendo um sinal de largada, representando um future que só avança quando alguém chama poll."
    caption="`async` não roda sozinho: é uma máquina de estados que espera alguém chamar `poll`."
    size="small"
    align="right"
/>

No módulo intermediário você usou `tokio::spawn`, `select!` e `timeout` como
caixas-pretas. No Módulo 02 o `armazem` ganhou sharding,`Mutex` por shard e
um ator de importação. Agora o problema muda de pergunta: **quem chama o quê
quando um future devolve `Pending`, e quem acorda o executor quando há
progresso?**

O `armazem-runtime`, que nasce neste módulo, responde a essa pergunta em
algumas centenas de linhas. O primeiro passo é entender o contrato de
`Future`, que o compilador já usa quando transforma `async { ... }` em uma
máquina de estados.

## O trait `Future`

```rust showLineNumbers
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Há três detalhes de assinatura que carregam o modelo inteiro:

| Parte | Por quê |
| --- | --- |
| `Pin<&mut Self>` | depois que um future começa a ser pollado, ele não pode ser movido; o `Pin` cobra isso (Aula 2) |
| `&mut Context<'_>` | é pelo contexto que o future obtém o `Waker` de quem está dirigindo a execução |
| `Poll<Output>` | `Ready(valor)` termina a operação; `Pending` diz “ainda não, me acorde depois” |

O `poll` é não bloqueante por contrato: ele deve fazer uma tentativa, guardar o
estado necessário e devolver. Se bloquear a thread, todas as outras tarefas que
moram no mesmo executor param.

## Future é preguiçoso e é máquina de estados

`async { ... }` e `async fn` não executam nada quando são criados. Eles
devolvem um valor que implementa `Future`; o código só anda quando alguém
chama `poll`. Cada `await` é um ponto de suspensão: o compilador transforma as
variáveis vivas naquele ponto em campos da máquina de estados.

O exemplo abaixo escreve um future sem `async`/`await`: `TresPassos` avança um
contador a cada `poll`, pede para ser pollado de novo com `wake_by_ref()` e só
devolve `Ready` no terceiro passo.

<InteractiveCodeSnippet
    src="code/mod21/future-manual.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
poll 1: Pending (pedindo nova chance)
poll 2: Pending (pedindo nova chance)
poll 3: Ready
total=50
```

O `block_on` do snippet é deliberadamente ingênuo: ele chama `poll` em um
laço até receber `Ready`. Em um executor de verdade, o `Pending` devolve o
controle para a fila de tarefas prontas, e o `Waker` enfileira a tarefa quando
há progresso — nada de girar CPU sem motivo.

## O contrato do `Waker`

O `Waker` é um handle clonável e barato que sabe acordar a tarefa certa. Ele
implementa `Send + Sync`; por isso pode ser guardado em uma thread de I/O, em
um timer ou em um ator que chama `wake()` de fora do executor.

As regras práticas:

- **antes de devolver `Pending`**, o future precisa guardar o `Waker` (ou
  registrar uma fonte que o acorde) para que alguém possa chamá-lo;
- **acordar não é agendar imediatamente**: o executor decide quando chamar
  `poll` de novo; o `Waker` só sinaliza que há progresso;
- **wake espúrio não quebra o contrato**, mas polling sem wake também é
  permitido; o problema é esquecer de acordar quando o trabalho realmente
  ficou pronto;
- **nunca poll depois de `Ready`**: o future foi consumido; guardar o valor e
  não chamar `poll` de novo é responsabilidade de quem dirige a execução.

```mermaid
sequenceDiagram
    accTitle: Ciclo de um Future no executor
    accDescr: O executor tira a tarefa da fila de prontas, chama poll; o future guarda o waker e devolve Pending. Quando uma fonte de I/O ou timer chama wake, o waker enfileira a tarefa de novo e o executor chama poll outra vez.
    participant E as Executor
    participant T as Tarefa
    participant F as Fonte (timer/IO)
    E->>T: poll(cx)
    T->>F: guarda waker e devolve Pending
    F-->>E: waker.wake() enfileira tarefa
    E->>T: poll(cx) novamente
    T-->>E: Ready(valor)
```

## Um executor mínimo

Um executor tem pelo menos três peças: a fila de tarefas prontas, o waker que
enfileira o ID da tarefa e o laço que chama `poll`. O snippet abaixo simula
duas tarefas que cedem a vez (`CedeVez`) antes de devolver `42`.

<InteractiveCodeSnippet
    src="code/mod21/executor-minimo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
resultado=42
polls=3
```

O primeiro `poll` executa o primeiro `CedeVez`, ele se auto-acorda e devolve
`Pending`; o segundo `poll` chega ao segundo `CedeVez` e devolve `Pending`; o
terceiro termina a raiz e devolve `42`. O contador `polls=3` mostra que o
executor só voltou à fila quando o waker pediu.

No `armazem-runtime`, o mesmo desenho aparece com duas diferenças:

1. o `Spawner` guarda os futures em `Rc<RefCell<HashMap<_, _>>>` (o executor é
   single-thread, como o `current_thread` do Tokio) e os wakers em `Arc` só
   compartilham a fila de IDs;
2. quando a fila esvazia, o `Executor` não faz `yield_now`: ele consulta o
   `Reactor` pelo próximo timer e bloqueia em `mio::Poll` até um evento de I/O
   ou um wake de outra thread (Aula 4).

## No `armazem`: o laço do executor

O coração do `Executor::block_on` no laboratório é este laço:

```rust showLineNumbers
loop {
    while let Some(id) = self.fila.retirar() {
        if id == ID_RAIZ {
            if let Poll::Ready(valor) = raiz.as_mut().poll(&mut cx_raiz) {
                return valor;
            }
            continue;
        }
        let futuro = self.tarefas.borrow_mut().futuros.remove(&id);
        let Some(mut futuro) = futuro else {
            continue;
        };
        let waker = Waker::from(Arc::new(WakeTarefa {
            id,
            fila: Arc::clone(&self.fila),
            reator: Arc::clone(&self.reator),
        }));
        let mut cx = Context::from_waker(&waker);
        if futuro.as_mut().poll(&mut cx).is_pending() {
            self.tarefas.borrow_mut().futuros.insert(id, futuro);
        }
    }

    let timeout = self.reator.proximo_timeout();
    self.reator.processar(timeout).expect("o reactor mio falhou");
}
```

O `Pin<Box<dyn Future<Output = ()>>>` de cada tarefa é retirado do mapa antes
do `poll`, para que o próprio future possa chamar `Spawner::spawn` sem
encontrar o `RefCell` emprestado. Quando o loop esvazia, o executor dorme no
reactor em vez de queimar CPU. O passo 1 do laboratório isola esse mecanismo;
o passo 2 liga o reactor.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| devolver `Pending` sem guardar/registrar o `Waker` | a tarefa nunca mais é acordada | guarde `cx.waker().clone()` ou registre a fonte antes de retornar |
| bloquear dentro de `poll` (`thread::sleep`, leitura síncrona) | todas as tarefas do executor param | devolva `Pending` e registre o waker; I/O bloqueante vai para thread/pool |
| chamar `poll` de novo depois de `Ready` | contrato violado; pode causar panic | remova a tarefa e guarde o valor |
| usar `thread::sleep` como “driver” de I/O | latência artificial e escala ruim | timer do reactor com deadline |
| compartilhar `Rc<RefCell<_>>` entre threads | não compila ou seria data race | a fila de IDs usa `Arc<Mutex<_>>`; futures ficam na thread do executor |
| acordar sem progresso em loop | CPU alta sem avanço | só chame `wake` quando houver dado/evento/timer pronto |

## Resumo

- `Future::poll` é uma tentativa não bloqueante; `Pending` exige um waker
  registrado para retomar.
- Futures são preguiçosos: criar não executa; quem executa é o executor.
- `Context` carrega o `Waker`; `Wake` com `Arc` é a implementação padrão de um
  waker que enfileira uma tarefa.
- Um executor mínimo é fila + waker + laço de `poll`; o runtime do `armazem`
  acrescenta reactor e timers a esse esqueleto.
- No `armazem`, `Executor::block_on` retira o future do mapa antes do `poll` e
  dorme no reactor quando a fila fica vazia.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="1-future-poll-waker"
/>

O `Pin` já apareceu na assinatura de `poll`; a próxima aula explica por que ele
é obrigatório e como escrever combinadores sem `unsafe`:
[`Pin`, `Unpin` e combinadores seguros](./2-pin-unpin-combinadores.md).
