---
sidebar_position: 1
sidebar_label: 1. Fundamentos e brokers
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Fundamentos e brokers

## Objetivo

- entender a fila como desacoplamento entre API e worker;
- distinguir produtor, consumidor e competing consumers;
- explicar ack, nack, redelivery e DLQ;
- diferenciar at-least-once, at-most-once e o "exactly-once" efetivo;
- separar comandos de eventos e definir um contrato `Mensagem` com `serde`;
- comparar RabbitMQ e SQS e subir a infraestrutura local.

<LessonFigure
    name="quadro-negro"
    alt="Ferris desenhando um produtor, uma fila e dois consumidores concorrentes em um quadro-negro."
    caption="A fila desacopla quem publica de quem processa e permite escalar consumidores."
    size="small"
    align="right"
/>

Sem fila, `POST /importacoes` faz validação, chama o banco e ainda tenta
processar o arquivo inteiro antes de responder. Se o processamento cair, o
cliente perde o pedido; se dois workers processam a mesma mensagem, o efeito
duplica. A fila muda o problema: a API confirma o recebimento do comando e o
worker assume a entrega, com confirmações e retentativas explícitas.

## Produtor, fila e consumidores

- **Produtor:** publica mensagens na fila ou no exchange. Não conhece quem
  processa.
- **Consumidor:** recebe, processa e confirma. Pode haver vários consumidores
  na mesma fila: são **competing consumers**, cada mensagem vai para um deles.
- **Broker:** guarda mensagens duráveis, controla entrega e visibilidade e
  aplica políticas como dead-letter.

Uma mensagem nasce com uma **chave de mensagem** (o contrato), não com uma
referência a um objeto em memória. Por isso o contrato precisa ser explícito e
versionável.

```mermaid
flowchart LR
    P[API / produtor] -->|publica comando| Q[(Fila)]
    Q -->|entrega| C1[Worker 1]
    Q -->|entrega| C2[Worker 2]
    C1 -->|ack| Q
    C2 -->|nack| Q
    Q -.->|após limite de tentativas| D[(DLQ)]
```

Os dois workers são **competing consumers**: cada mensagem vai para apenas um
deles por vez. O que um confirma não é reentregue ao outro.

## Entrega: ack, nack e redelivery

O modelo predominante é **at-least-once**: o broker entrega, conversa uma
confirmação (ack) e, se a confirmação não chegar antes do timeout, reentrega.
Se o consumidor processou e caiu antes do ack, a mensagem volta e o efeito
pode acontecer duas vezes. A aula 4 resolve isso com idempotência.

```mermaid
sequenceDiagram
    participant B as Broker
    participant C as Consumidor
    participant D as DLQ
    B->>C: entrega mensagem
    alt processou e confirmou
        C->>B: ack
        Note over B: mensagem sai da fila
    else falha transitória ou queda
        Note over B: timeout ou canal fechado
        B->>C: redelivery (nova tentativa)
    else falha permanente
        C->>B: nack sem requeue
        B->>D: mensagem vai para a DLQ
    end
```

| Conceito | RabbitMQ | SQS |
| --- | --- | --- |
| Confirmação | `basic_ack` no delivery | `DeleteMessage` com `ReceiptHandle` |
| Recusar e devolver | `basic_nack(requeue=true)` | não apagar; `ChangeMessageVisibility(0)` |
| Recusar e mandar para DLQ | `basic_nack(requeue=false)` com DLX na fila | Redrive Policy com `maxReceiveCount` |
| Visibilidade | entrega fica não confirmada no canal | visibility timeout por mensagem |
| Redelivery automática | ao fechar canal/conexão com mensagens não confirmadas | quando o visibility timeout expira |

- **at-most-once:** confirma antes de processar ou usa entrega sem ack. Pode
  perder mensagem.
- **at-least-once:** confirma depois de processar. Pode duplicar.
- **exactly-once efetivo:** não é um botão do broker. Você obtém o efeito
  "uma vez só" combinando at-least-once com um consumidor idempotente e uma
  inbox transacional. RabbitMQ e SQS standard não garantem exactly-once de
  ponta a ponta; SQS FIFO oferece deduplicação e ordem dentro de um grupo, mas
  o efeito no banco continua sob sua responsabilidade.

## DLQ e poison message

Uma **poison message** é uma mensagem que sempre falha (JSON inválido, campo
ausente, regra de negócio violada). Se ela voltar para a fila para sempre, o
consumidor entra em loop e bloqueia o progresso. A saída é limitar tentativas
e mover a mensagem para uma **Dead Letter Queue (DLQ)**:

- no RabbitMQ, a fila declara `x-dead-letter-exchange` e
  `x-dead-letter-routing-key`; o `nack(requeue=false)` (ou expiração/TTL) envia
  a mensagem para a exchange de dead-letter;
- no SQS, a fila declara `RedrivePolicy` com `deadLetterTargetArn` e
  `maxReceiveCount`; depois desse número de recebimentos sem `DeleteMessage`,
  o SQS move a mensagem para a DLQ.

DLQ não é lixo: é uma fila de investigação. Opere-a com alarme de profundidade
e um procedimento para reprocessar depois de corrigir a causa.

## Comandos e eventos

- **Comando:** pede uma ação a um consumidor (`importacao.criada` com SKU e
  preço). Em geral um consumidor só processa; falha é erro e deve ir para
  retry/DLQ.
- **Evento:** informa que algo aconteceu (`produto.importado`). Pode ter vários
  assinantes; cada um reage de forma independente.

O fluxo do módulo usa um comando: `POST /importacoes` publica
`ComandoImportacao`; o worker executa e confirma.

## Contrato `Mensagem` com `serde`

O envelope é o mesmo nos dois brokers, só muda o transporte (propriedades AMQP
ou atributos SQS).

<InteractiveCodeSnippet
    src="code/mod16/mensagem-contrato.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
json: {"id":"importacao-001","correlation_id":"req-2026-001","tipo":"importacao.criada","payload":{"comando":"criar_produto","sku":"SKU-010","nome":"Boné","preco_centavos":3590}}
comando: criar_produto sku=SKU-010 preco=3590 correlation=req-2026-001
```

Pontos do contrato:

- `id` identifica a mensagem para idempotência e logs; o `correlation_id`
  liga a mensagem à requisição HTTP que a originou.
- `payload` é um enum com tag interna (`#[serde(tag = "comando")]`), então
  novos comandos entram sem quebrar o envelope.
- O mesmo tipo serve para JSON no corpo e para metadados em headers/atributos.
  Valide a mensagem recebida e trate erro de desserialização como poison
  message.

## RabbitMQ versus SQS

| Aspecto | RabbitMQ | SQS |
| --- | --- | --- |
| Modelo de entrega | push para consumidores registrados | pull por `ReceiveMessage` |
| Roteamento | exchanges direct, topic, fanout e bindings | fila simples, sem exchange |
| Ack | manual por delivery no canal | `DeleteMessage` com receipt handle |
| Ordem | por fila, com um consumidor; single active consumer ajuda | standard sem garantia; FIFO com `MessageGroupId` |
| DLQ | dead-letter exchange declarada na fila | Redrive Policy com `maxReceiveCount` |
| Deduplicação | não nativa | FIFO com `MessageDeduplicationId` |
| Operação local | container próprio `rabbitmq:4-management-alpine` | Floci emula SQS/SNS em `:4566` |
| Crate Rust | `lapin` | `aws-sdk-sqs` + `aws-config` |

O **Floci emula serviços AWS (SQS e SNS em `:4566`)**; ele **não emula
RabbitMQ**. Por isso o `compose.yaml` do módulo sobe os dois: Postgres 17,
RabbitMQ 4 management e Floci. As variáveis de ambiente e as opções de
instalação estão no [índice do módulo](./index.md#obtendo-o-floci).

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| mensagem processada duas vezes | at-least-once sem idempotência | inbox no banco na mesma transação (aula 4) |
| mensagem perdida após queda | ack antes de processar | confirme só depois do efeito |
| poison message em loop | sempre nack com requeue ou sem DLQ | limite tentativas e configure DLQ |
| consumidor bloqueado | prefetch alto ou concorrência sem limite | comece com prefetch/visibilidade baixos |
| ordem quebrada | vários consumidores na mesma fila standard | single active consumer ou FIFO com grupo |
| RabbitMQ "connection refused" | container ainda inicializando | espere o healthcheck antes de conectar |
| SQS "queue does not exist" no Floci | endpoint ou região errados | use `AWS_ENDPOINT_URL` e `us-east-1` |

## Resumo

- Fila desacopla produtor e consumidor e permite competing consumers.
- Ack depois do processamento dá at-least-once; duplicatas são esperadas.
- DLQ limita o dano de poison messages e precisa de operação.
- Comandos pedem ação; eventos anunciam fato. O envelope `Mensagem` leva `id`,
  `correlation_id`, `tipo` e `payload`.
- RabbitMQ é push com exchanges e DLX; SQS é pull com visibility timeout e
  Redrive Policy. O Floci emula SQS; RabbitMQ roda em container próprio.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="1-fundamentos-brokers"
/>

Agora você vai declarar topologia e publicar com confirmação usando `lapin`:
[RabbitMQ com lapin](./2-rabbitmq-lapin.md).
