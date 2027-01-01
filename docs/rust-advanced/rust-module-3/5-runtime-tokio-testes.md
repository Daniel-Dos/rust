---
sidebar_position: 5
sidebar_label: 5. Runtime, Tokio e testes
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Runtime, Tokio e testes determinísticos

## Objetivo

- listar as peças de um runtime de produção além do executor mínimo;
- comparar o `armazem-runtime` com `current_thread`/`multi_thread` do Tokio;
- entender onde I/O driver, time driver e blocking pool entram no Tokio;
- escrever o mesmo tipo de teste com `#[tokio::test(start_paused = true)]` e
  `spawn_blocking`;
- testar futures, tempo e cancelamento sem depender de `sleep` real;
- fechar o desenho do `armazem` no Módulo 03 com testes executáveis.

<LessonFigure
    name="lab"
    alt="Ferris de jaleco observando um painel com tarefas, timers e sockets conectados a um runtime, representando a organização do Tokio."
    caption="Um runtime é a soma de agendador, reator de I/O, driver de tempo e uma política para trabalho bloqueante."
    size="small"
    align="right"
/>

O `armazem-runtime` já tem o necessário para rodar um servidor: executor
single-thread, reactor `mio`, timers, timeout, seleção e sinal de shutdown.
O Tokio oferece muito mais por cima disso, e a melhor forma de entender o que
ele realmente agrega é comparar peça por peça e repetir um teste na API dele.

O laboratório continua em `std` + `mio`: o Tokio **não** entra nas dependências
do runtime do `armazem`. Nesta aula, a comparação conceitual ganha exemplos
separados de Tokio, com as features indicadas, para confrontar os dois
desenhos.

## Anatomia de um runtime

Um runtime é composto por peças com responsabilidades separadas; a tabela
compara nosso runtime didático com o Tokio:

| Peça | No `armazem-runtime` | No Tokio |
| --- | --- | --- |
| agendador | fila de IDs prontos + `Waker` que enfileira | fila local por worker, work-stealing no `multi_thread` |
| executor raiz | `Executor::block_on` | `Runtime::block_on` / `#[tokio::main]` |
| I/O | `Reactor` com `mio::Poll` | I/O driver sobre `mio` com registro de recursos próprios (`TcpListener`, `TcpStream`, …) |
| tempo | heap de timers + `Relogio` | time driver com wheel/hierarquia de timers e `sleep`/`interval`/`timeout` |
| trabalho bloqueante | fora do runtime (ou thread separada) | blocking pool acessada por `spawn_blocking` |
| tarefas locais | executor é single-thread (`Rc<RefCell<_>>`) | `current_thread`, `LocalSet`/`spawn_local` para `!Send` |
| cancelamento | drop do future | drop/`abort` e combinadores cancel-safe |

O nosso executor é **single-thread de propósito**: os futures ficam em
`Rc<RefCell<HashMap<_, _>>>` e não precisam de `Send`. O `Waker` continua
`Send + Sync` para que timers, sockets e outras threads possam acordar a fila.
É o mesmo recorte que o Tokio chama de `current_thread`: um worker, sem
work-stealing, com I/O e timers compartilhando a thread.

```mermaid
flowchart TD
    accTitle: Organizacao do runtime do armazem
    accDescr: O Executor possui fila de tarefas e Spawner; compartilha o Reactor com o reactor mio e o heap de timers. O Reactor usa o Relogio, que pode ser real ou manual. Sockets TCP se registram no Reactor.
    EXE["Executor<br/>fila + block_on"] --> REA["Reactor<br/>Poll + Events"]
    SPA["Spawner<br/>spawn de tarefas"] --> EXE
    REA --> MIO["mio::Poll"]
    REA --> REL["Relogio<br/>Real ou Manual"]
    NET["TcpListener / TcpStream"] -->|"register / waker"| REA
    TIMER["Sleep / Timeout / Selecionar"] -->|"timers e wakers"| REA
```

## Como o Tokio organiza runtime, timers e I/O

- **Runtime** é o objeto que possui os drivers e os workers. `Runtime::new()`
  cria um `multi_thread`; `Builder::new_current_thread().enable_all()` cria um
  runtime de um worker com I/O e tempo habilitados. `block_on` gira o future
  raiz até completar.
- **`spawn`** entrega o future ao agendador e devolve `JoinHandle<T>`. No
  `multi_thread`, as tarefas precisam ser `Send + 'static` porque podem migrar
  entre workers; no `current_thread`, ainda precisam ser `'static`, e para
  `!Send` existe `LocalSet`/`spawn_local`.
- **I/O driver** é o reactor `mio` do Tokio com tipos próprios e registro
  automático. Quando você chama `tokio::net::TcpStream::read`, o driver cuida
  de readiness e acorda a task; você não vê `Token` nem `Registry` no código
  de aplicação.
- **Time driver** administra `sleep`, `interval` e `timeout`; em testes, o
  atributo `#[tokio::test(start_paused = true)]` inicia o relógio pausado, e
  `tokio::time::advance(Duration).await` (ou o avanço automático quando o
  runtime fica ocioso) faz o tempo andar sem esperar tempo real. Os dois exigem
  a feature `test-util`.
- **Blocking pool** tira do worker chamadas que não têm versão async
  (`std::fs`, CPU, driver síncrono) via `spawn_blocking`. Bloquear um worker
  async trava todas as tasks daquele worker, e no `current_thread` trava o
  runtime inteiro.

O snippet abaixo reúne as peças em um `main` só: cria um runtime
`current_thread` com I/O e tempo, spawna uma task cliente, limita o `accept`
com `timeout` e manda uma soma síncrona para a blocking pool.

<InteractiveCodeSnippet
    src="code/mod21/tokio-runtime.rs"
    allowExecute={false}
    allowEdit={true} />

Saída esperada:

```text
recebido=ping soma=5050
```

O `Builder::new_current_thread().enable_all().build()?` é o que
`#[tokio::main(flavor = "current_thread")]` gera por baixo; `Runtime::new()`
usa o `multi_thread`, com workers e work-stealing. A troca entre os dois não
muda o código das tasks, mas muda o que pode rodar dentro delas (`Send` no
`multi_thread`).

O erro clássico de quem vem de `thread::spawn` é achar que cada task é uma
thread: podem ser milhares de tasks em um worker; uma chamada `std::fs::read`
bloqueante tira o worker do ar tanto quanto em nosso executor.

## Testes determinísticos sem `sleep`

Testes de async devem evitar `sleep` como sincronização. Há três técnicas
complementares:

1. **poll manual** de um future com `Context`/`Waker` controlado: o teste
   decide quando cada `poll` acontece e verifica se o waker foi chamado;
2. **relógio falso**: `RelogioManual` avança o tempo e `Reactor::processar`
   entrega timers vencidos sem esperar o tempo real;
3. **sinal/barreira** para coordenar tarefas: o `Sinal` e os canais dizem
   exatamente quando o outro lado fez o que o teste espera.

O snippet abaixo é um teste autossuficiente que exercita a primeira técnica:

<InteractiveCodeSnippet
    src="code/mod21/teste-deterministico.rs"
    allowExecute={false}
    allowEdit={true} />

No workspace do módulo, esse teste vive em `aulas/tests/teste_deterministico.rs`:

```bash showLineNumbers
cd lets-rust-codigo/avancado/mod21
cargo test -p mod21-aulas --test teste_deterministico
```

Já o `armazem-runtime` tem `tests/tempo.rs` com `RelogioManual`: o teste poll
um `Sleep` de 50 ms, avança o relógio em 49 ms, confirma que nada acordou,
avança 1 ms e confirma que o waker foi chamado e o `Sleep` devolveu `Ready`.
Nenhum `thread::sleep` é usado.

### O mesmo teste no Tokio

O snippet abaixo é autossuficiente e reproduz as duas garantias centrais da
aula na API do Tokio: o primeiro teste vence um `timeout` de 50 ms sem esperar
50 ms reais, e o segundo mostra que `spawn_blocking` não prende o worker
single-thread.

<InteractiveCodeSnippet
    src="code/mod21/tokio-testes.rs"
    allowExecute={false}
    allowEdit={true} />

No workspace do módulo, o mesmo teste vive em `aulas/tests/tokio_testes.rs` e
roda com:

```bash showLineNumbers
cd lets-rust-codigo/avancado/mod21
cargo test -p mod21-aulas --test tokio_testes
```

As features necessárias ficam nas dev-dependencies do crate `aulas`:

```toml showLineNumbers
[dev-dependencies]
tokio = { version = "1", features = ["macros", "rt", "time", "test-util"] }
```

A correspondência com o nosso runtime é direta:

| `armazem-runtime` | Tokio |
| --- | --- |
| `RelogioManual` + `Reactor::processar` | `#[tokio::test(start_paused = true)]` + `tokio::time::advance` |
| `Executor` single-thread | `#[tokio::test(flavor = "current_thread")]` |
| thread separada para trabalho bloqueante | `tokio::task::spawn_blocking` |

O tempo pausado elimina a espera do relógio nos testes de tempo, mas não
substitui sincronização por canais/barreiras nem dispensa verificar
invariantes.

## No `armazem`: o estado final do Módulo 03

O servidor do laboratório atende comandos textuais em uma conexão por linha:

- `inserir <chave> <valor>`, `obter <chave>`, `remover <chave>`,
  `listar [prefixo]`, `saude` e `encerrar`;
- cada conexão é uma task no `Executor`; o `Spawner` a enfileira e o
  `Reactor` acorda a leitura/escrita quando há readiness;
- `reator.timeout(config.timeout, ...)` limita leitura e escrita; o
  `Timeout` vence, responde `erro: timeout` e dropa o future;
- `Sinal` de shutdown para o laço de aceitação; ao receber `encerrar`, a
  resposta é escrita antes de `shutdown.disparar()`;
- quando o `block_on` retorna, o `Executor` é dropado e as conexões que ainda
  estavam abertas são canceladas pelo `Drop` dos futures e dos `TcpStream`.

O protocolo textual é **temporário**: o Módulo 04 substitui a linha por um
protocolo binário versionado (`GET`, `PUT`, `DELETE`, `SCAN`) com framing e
limites explícitos. O que permanece é o runtime, o `TcpListener`/`TcpStream`
assíncrono, o timeout e a disciplina de cancelamento.

A CLI do `armazem-cli` e a crate `armazem-import` continuam funcionando
exatamente como no Módulo 02; o servidor é um novo binário que compõe
`ArmazemSharded` e o runtime, sem alterar a porta `Armazem`.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| chamar `block_on` de dentro de um contexto async | panic/reentrância inválida | use `.await`; reserve `block_on` para a borda síncrona |
| rodar I/O bloqueante dentro de uma task | o worker para e todas as tasks atrasam | use `spawn_blocking` (Tokio) ou operação não bloqueante no reactor |
| exigir `Send` de um executor `Rc<RefCell<_>>` | não compila ou precisa de repensar o desenho | no single-thread use `current_thread`; adote `Arc<Mutex<_>>`/work-stealing se precisar de múltiplas threads |
| testar timeout com `sleep` curto | teste lento e instável em CI carregada | `RelogioManual` + `processar(Some(Duration::ZERO))` |
| disparar shutdown sem esperar a resposta | cliente recebe conexão fechada | escreva `ok: encerrando` antes de `shutdown.disparar()` |
| deixar tarefas destacadas sem dono no shutdown | tarefas continuam usando recursos após o fim | o `Executor` dropa todas as tarefas; cancele/limpe no `Drop` |
| comparar nosso runtime com Tokio ignorando `spawn_blocking` | conclusão errada sobre pontos de bloqueio | bloqueio de CPU/fs continua sendo problema em qualquer runtime |

## Resumo

- Runtime = agendador + I/O driver + time driver + política para bloqueio;
  o Tokio adiciona multi-thread/work-stealing e blocking pool.
- Nosso runtime é `current_thread` de propósito: futures em `Rc<RefCell<_>>`,
  `Waker` `Send + Sync`, reactor `mio` e timers no mesmo laço.
- Testes determinísticos usam poll manual, `RelogioManual` e `Sinal`; `sleep`
  real não é ferramenta de sincronização.
- No Tokio, o equivalente é `#[tokio::test(start_paused = true)]` (com
  `tokio::time::advance`) e `spawn_blocking` para tirar trabalho bloqueante do
  worker; o teste da aula usa Tokio só como dev-dependency, fora do runtime do
  `armazem`.
- O `armazem-server` do Módulo 03 é concorrente, tem timeout por conexão e
  shutdown que cancela conexões ociosas.
- O protocolo textual é provisório; o binário versionado chega no Módulo 04.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="5-runtime-tokio-testes"
/>

Agora o desenho está completo. No [laboratório](./6-laboratorio.md), ele vira o
`armazem-runtime` e o `armazem-server` em quatro etapas cumulativas.
