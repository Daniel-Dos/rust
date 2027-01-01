---
sidebar_position: 4
sidebar_label: 4. Reactor, mio e timers
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Reactor com `mio` e timers

## Objetivo

- explicar o modelo de readiness e por que I/O assíncrono não é “thread que
  lê”;
- usar `mio::Poll`, `Registry`, `Token`, `Interest`, `Events` e `mio::Waker`;
- entender a armadilha de edge-triggered e a rechecagem após registrar o waker;
- implementar timers com heap de deadlines e integrá-los ao `Timeout`;
- reconhecer o papel do reactor no runtime do `armazem`.

<LessonFigure
    name="quadro-negro"
    alt="Ferris apontando para um quadro com eventos de I/O e prazos de timer chegando a um laço central, representando um reactor."
    caption="O reactor transforma readiness de sockets e deadlines em wake de tarefas."
    size="small"
    align="right"
/>

O executor da Aula 1 sabe pollar futures, mas ainda não sabe **quando** pollar
de novo. Um `sleep` não existe sozinho; um `TcpStream` só diz que está pronto
quando o sistema operacional avisa. O **reactor** é a peça que conversa com o
kernel via `epoll`/`kqueue`/`IOCP` (através do `mio`) e com o relógio, e
traduz esses eventos em `Waker::wake`.

## Readiness, não bloqueio

Um socket em modo não bloqueante responde `WouldBlock` quando a operação não
pode acontecer agora. O reactor não fica lendo em modo bloqueante: ele espera
o sistema operacional dizer que **há readiness** para leitura ou escrita e só
então acorda a tarefa dona do socket.

```mermaid
flowchart LR
    accTitle: Fluxo de readiness até o Future
    accDescr: O socket é registrado no mio::Poll com um Token. O Poll devolve eventos quando há readiness. O reactor encontra o waker do Token, chama wake e a tarefa volta para a fila do executor, que tenta read/write novamente e trata WouldBlock.
    SOCK["TcpStream não bloqueante"] -->|"register(Token, Interest)"| POLL["mio::Poll"]
    POLL -->|"Events"| REATOR["Reactor"]
    REATOR -->|"waker.wake()"| EXEC["Executor"]
    EXEC -->|"poll de novo"| FUT["Future de leitura"]
    FUT -->|"read / WouldBlock"| SOCK
```

Os tipos do `mio` que aparecem no caminho:

| Peça | Papel |
| --- | --- |
| `Poll` | objeto que espera eventos do sistema operacional; `poll(&mut Events, timeout)` bloqueia até evento ou timeout |
| `Registry` | registro/remoção de fontes com `Token` e `Interest` |
| `Token` | identifica a fonte no evento; o runtime gera um token único por socket |
| `Interest::READABLE` / `WRITABLE` | que tipo de readiness a fonte quer observar |
| `Events` | lista de eventos devolvida por `Poll::poll` |
| `mio::Waker` | acorda o `Poll` a partir de outra thread ou de um wake de task |

O `armazem-runtime` reserva o `Token(0)` para o `mio::Waker` e gera tokens a
partir de `1` com um `AtomicUsize`.

## O exemplo com `mio`

O esqueleto de uso do `mio` é pequeno: criar o `Poll`, registrar cada fonte
com um `Token` e um `Interest`, e chamar `poll` num laço para receber eventos:

```rust showLineNumbers
let mut poll = Poll::new()?;
let mut eventos = Events::with_capacity(64);
poll.registry()
    .register(&mut listener, Token(1), Interest::READABLE)?;

loop {
    poll.poll(&mut eventos, proximo_timeout)?;
    for evento in &eventos {
        // o reactor procura o waker associado a `evento.token()`
        // e chama `wake()` fora de qualquer lock
    }
}
```

O snippet completo abaixo cria um `Poll`, vincula um `TcpListener` em
`127.0.0.1:0`, registra o listener no token 1 e espera um evento de aceitação.
Depois que o cliente conecta, o stream aceito é registrado no token 2 e o loop
só lê quando o reactor avisa que há bytes.

<InteractiveCodeSnippet
    src="code/mod21/reactor-mio.rs"
    allowExecute={false}
    allowEdit={true} />

Como o snippet depende de `mio`, rode no workspace
[`lets-rust-codigo/avancado/mod21`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod21)
ou adicione `mio = { version = "1.2", features = ["net", "os-poll"] }`.

Saída esperada:

```text
evento=aceitacao
evento=leitura
bytes=ping
```

Repare que o `TcpStream` retornado por `listener.accept()` **não** vem
registrado automaticamente no `Poll` do `mio`; é preciso registrar com um
token e interesse. Esquecer esse registro produz um stream que nunca acorda a
tarefa.

### Edge-triggered e a rechecagem

O `mio` usa notificação edge-triggered: o evento diz que a fonte mudou de
estado, não que ela continua pronta. Isso cria uma corrida clássica:

1. o future tenta `read` e recebe `WouldBlock`;
2. antes de registrar o waker, chegam bytes e o evento é consumido pelo
   reactor;
3. o future registra o waker e devolve `Pending`, e ninguém mais acorda.

A defesa no `armazem-runtime` é dupla:

- o reactor guarda tokens que chegaram sem waker em `prontos_io`; quando um
  waker é registrado para esse token, ele é acordado na hora;
- o adaptador registra o waker e **recheca** a operação (`read`/`accept`)
  antes de devolver `Pending`.

Essa é a mesma disciplina de “publicar antes de dormir” que você viu em
`Release`/`Acquire`, aplicada a eventos de I/O.

## Timers com heap de deadlines

Um timer não precisa de thread própria por operação. O reactor mantém um
`BinaryHeap<Reverse<(Instant, u64)>>` com pares `(deadline, id)`. O `Reverse`
faz o menor prazo ficar no topo. Em cada volta, o reactor:

- pergunta o próximo deadline e calcula quanto `Poll::poll` pode bloquear;
- depois de acordar (por evento ou timeout), retira do heap todos os prazos
  que já venceram e acorda os wakers correspondentes;
- remove timers cancelados por `Drop` de forma preguiçosa (o heap pode conter
  entradas antigas; o mapa de wakers diz se o id ainda vale).

O snippet abaixo mostra o heap e a coleta de vencidos sem depender de
`mio`:

<InteractiveCodeSnippet
    src="code/mod21/timer-minimo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
proximo_em_ms=10
vencidos_15ms=[0]
vencidos_40ms=[1]
ids=0,1
```

No runtime completo, cada `Sleep` guarda um `deadline` e um `id` de timer. O
primeiro `poll` pendente registra o waker do future no reactor; quando o
deadline é alcançado, o reactor chama `wake` e o `Executor` polla o `Sleep`
de novo, que devolve `Ready`. O `Sleep::drop` cancela o id para que um future
dropado não acorde depois.

## No `armazem`: o reactor e a rede

A crate `armazem-runtime` divide o trabalho em peças pequenas:

| Arquivo | Responsabilidade |
| --- | --- |
| `clock.rs` | `Relogio`, `RelogioReal` e `RelogioManual` (testes determinísticos) |
| `reactor.rs` | `Poll`, tokens, wakers de I/O, heap de timers, `Sleep`, `Timeout` e `Selecionar` |
| `net.rs` | `TcpListener` e `TcpStream` assíncronos sobre readiness, com rechecagem e `Drop` |
| `executor.rs` | fila, `Spawner`, `block_on` e chamada de `Reator::processar` quando a fila esvazia |
| `sinal.rs` | `Sinal` de shutdown de uso único |

O `Reactor::processar` faz `poll.poll(&mut eventos, timeout)`, percorre
`Eventos`, retira wakers de `wakers_io` (ou marca em `prontos_io`), processa
timers vencidos e chama `wake` fora dos locks. O `proximo_timeout` é calculado
pelo relógio; com `RelogioManual`, `limitar_espera` devolve `Duration::ZERO`
para os testes avançarem o tempo na mão.

Os sockets usam `WouldBlock` como sinal de `Pending`, nunca como erro. O
`TcpStream::ler` e `TcpStream::escrever` registram o waker e rechecam; o
`escrever_tudo` trata escrita parcial. O `Drop` deregistra a fonte e remove o
waker do token.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `read`/`write` bloqueante dentro do reactor | trava o laço inteiro | `set_nonblocking(true)` e tratar `WouldBlock` como `Pending` |
| devolver `Pending` sem registrar o waker | tarefa nunca acorda | registre `cx.waker().clone()` antes de retornar |
| perder o evento por registrar o waker depois de checar | perda de wake em edge-triggered | recheque após registrar e mantenha `prontos_io` no reactor |
| reutilizar `Token` para dois sockets | eventos vão para o waker errado | gere tokens únicos; reserve o token do `mio::Waker` |
| transformar todo erro em `Pending` | erros reais viram travamento | só `WouldBlock` é `Pending`; o resto é `Ready(Err)` |
| confundir `timeout` do `poll` com `Timeout` de future | bloqueio maior/menor que o combinador | `proximo_timeout` deriva do menor deadline; `Timeout` usa `Sleep` |
| esquecer `Drop` de timer/fonte | timer fantasma ou fonte removida tarde | cancele timer e deregistre socket no `Drop` |

## Resumo

- Reactor transforma readiness de I/O e deadlines de timer em `Waker::wake`.
- `mio::Poll` + `Registry` + `Token` + `Interest` + `Events` formam o
  registro de fontes; o `mio::Waker` acorda o poll de fora.
- Edge-triggered exige registrar o waker e rechecar a operação; `prontos_io`
  evita perder eventos.
- Timers vivem em um heap de deadlines; `Sleep` registra o waker no primeiro
  poll e cancela no `Drop`.
- No `armazem-runtime`, `reactor.rs` e `net.rs` fazem esse trabalho e o
  `Executor` dorme no reactor quando a fila fica vazia.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="4-reactor-mio-timers"
/>

Com o runtime funcionando, a última aula compara esse desenho com o Tokio e
mostra como testar tempo e concorrência sem `sleep`:
[Runtime, Tokio e testes determinísticos](./5-runtime-tokio-testes.md).
