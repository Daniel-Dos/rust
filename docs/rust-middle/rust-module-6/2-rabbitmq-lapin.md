---
sidebar_position: 2
sidebar_label: 2. RabbitMQ com lapin
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# RabbitMQ com `lapin`

## Objetivo

- conectar ao RabbitMQ com URI AMQP e `ConnectionProperties`;
- declarar exchange, fila durável, binding e DLQ com argumentos da fila;
- publicar com publisher confirm e aguardar a confirmação do broker;
- limitar mensagens em voo com `basic_qos` (prefetch);
- consumir com ack manual e enviar mensagens inválidas para a DLQ com
  `nack(requeue = false)`;
- reconhecer quando usar reconexão automática e quando controlar o ciclo.

<LessonFigure
    name="cargo"
    alt="Ferris descarregando cartas em uma esteira, representando o envio e a confirmação de mensagens no RabbitMQ."
    caption="A topologia é declarada uma vez; o publish só é garantido com confirm."
    size="small"
    align="right"
/>

A crate estável é `lapin` 4.13. Diferente de um cliente bloqueante, cada
operação é assíncrona e devolve um `Result`: conexão, canal, declaração de
fila, publish e ack podem falhar por rede ou por erro de protocolo. O
`Cargo.toml` mínimo:

```toml showLineNumbers
[dependencies]
lapin = "4.13"
futures-lite = "2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

`futures-lite` fornece `StreamExt` para iterar o `Consumer` com `.next()`.

## Conexão e canal

```rust showLineNumbers
use lapin::{Connection, ConnectionProperties};

let addr = std::env::var("AMQP_ADDR")
    .unwrap_or_else(|_| "amqp://catalogo:catalogo@localhost:5672/%2f".to_owned());
let props = ConnectionProperties::default()
    .with_connection_name("catalogo-api".into())
    .enable_auto_recover();
let conn = Connection::connect(&addr, props).await?;
let channel = conn.create_channel().await?;
```

- a URI AMQP contém usuário, senha, host, porta e virtual host (`%2f` é `/`);
- `Connection` é o socket TCP; `Channel` é o multiplexador barato onde as
  operações acontecem;
- use um canal para publicar e outro para consumir (ou um por consumidor),
  porque um erro de protocolo fecha o canal inteiro;
- `enable_auto_recover()` liga reconexão e recuperação de topologia. Depois de
  um erro recuperável, aguarde `channel.wait_for_recovery(error).await?` antes
  de continuar. Para controle próprio de backoff, faça o laço de reconexão no
  worker e não habilite a recuperação automática.

## Topologia durável e DLX

Declare exchange, fila de dead-letter, fila principal e bindings. Para o
`nack(requeue = false)` parar na DLQ, a fila principal precisa dos argumentos
`x-dead-letter-exchange` e, opcionalmente, `x-dead-letter-routing-key`.

```mermaid
flowchart LR
    P[Produtor] -->|basic_publish<br/>routing key| E{{Exchange<br/>catalogo.importacoes}}
    E -->|binding| Q[(Fila principal<br/>catalogo.importacoes)]
    Q -->|basic_consume<br/>prefetch 1| C[Worker]
    C -->|ack| Q
    C -->|nack requeue=false| E
    Q -.->|x-dead-letter-exchange| DX{{DLX<br/>catalogo.dlx}}
    DX -->|binding| D[(DLQ<br/>catalogo.importacoes.dlq)]
    D --> C
```

A fila principal aponta para a DLX por argumento; a exchange não sabe do ack.
Quem decide entre confirmar (`ack`) e recusar (`nack(requeue = false)`) é o
consumidor, e a mensagem só vai para a DLQ quando essa recusa chega ao broker.

<InteractiveCodeSnippet
    src="code/mod16/rabbitmq-produtor.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
topologia declarada: catalogo.importacoes (DLQ catalogo.importacoes.dlq)
publicada: importacao-001 | correlation=req-2026-001 | confirmada=true
```

O ponto delicado é o publisher confirm. `basic_publish` devolve um
`PublisherConfirm`; você precisa chamar `.await` uma segunda vez para receber a
confirmação do broker. Sem `confirm_select`, o retorno é
`Confirmation::NotRequested` e você não sabe se a mensagem chegou.

- `with_delivery_mode(2)` marca a mensagem como persistente;
- `with_content_type("application/json")`, `with_message_id` e
  `with_correlation_id` carregam metadados no envelope AMQP;
- filas e exchanges duráveis sobrevivem a reinício do broker, desde que o
  exchange e a mensagem também sejam persistentes.

## Consumo, prefetch e DLQ

<InteractiveCodeSnippet
    src="code/mod16/rabbitmq-consumidor-dlq.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
recebida: importacao-002 | valida -> ack
recebida: importacao-003 | preco invalido -> nack (requeue=false)
DLQ: importacao-003 | preco invalido
```

O que observar no consumidor:

- `basic_qos(1, BasicQosOptions { global: false })` limita a **uma** mensagem
  não confirmada por consumidor; use um valor compatível com a capacidade do
  worker em vez de deixar o broker empurrar tudo;
- `BasicConsumeOptions::default()` tem `no_ack: false`, então a confirmação é
  manual;
- sucesso chama `delivery.ack(BasicAckOptions::default())`;
- falha definitiva chama `delivery.nack(BasicNackOptions { multiple: false,
  requeue: false })`, que dead-lettera a mensagem;
- falha transitória deve usar `requeue: true` com backoff no consumidor (ou
  uma fila de retry) para não girar em loop quente;
- o consumer é um `Stream` de `Delivery`; erros aparecem como `Err` no
  iterador e encerram a iteração, então trate reconexão no laço externo.

`x-death` é um header adicionado pelo RabbitMQ quando a mensagem é
dead-letterada, com contagem e motivo (`rejected`, `expired`, `maxlen`). Use-o
para diagnóstico; o código acima lê o corpo da DLQ para confirmar a mensagem
venenosa.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `confirmada=false` ou `NotRequested` | faltou `confirm_select` ou o segundo `.await` | habilite no canal antes de publicar |
| fila some após reiniciar o broker | fila ou exchange não durável | `durable: true` e mensagem persistente |
| `PRECONDITION_FAILED - inequivalent arg` | fila já existe com argumentos diferentes | apague a fila em dev ou versione a topologia |
| mensagens acumuladas no worker | prefetch alto ou processamento lento | reduza `basic_qos` e dimensione consumidores |
| mensagem volta em loop | `nack` com `requeue=true` em erro permanente | `requeue=false` com DLX ou retry com limite |
| `consumer.next()` termina com erro | canal fechado ou conexão perdida | reconecte e recrie canal, consumidor e topologia |
| `AMQPValue` não converte `&str` | argumentos de fila são `FieldTable` | use `AMQPValue::LongString("valor".into())` |

## Resumo

- `lapin` 4 trabalha com `Connection`, `Channel` e `Consumer` assíncronos.
- Declare exchanges, filas duráveis, bindings e a DLQ com `x-dead-letter-*`.
- Publisher confirm exige `confirm_select` e duas esperas no `basic_publish`.
- `basic_qos` controla o prefetch; o ack é manual e vem depois do efeito.
- `nack(requeue = false)` envia para a DLX; `requeue = true` devolve para a
  fila e precisa de limite/backoff.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="2-rabbitmq-lapin"
/>

O próximo broker é gerenciado e baseado em pull: [SQS com Floci](./3-sqs-floci.md).
