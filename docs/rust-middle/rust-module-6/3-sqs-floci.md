---
sidebar_position: 3
sidebar_label: 3. SQS com Floci
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# SQS com Floci

## Objetivo

- entender o que é o Amazon SQS, o que é uma fila gerenciada e por que o
  consumidor puxa mensagens;
- reconhecer os elementos da API: URL e ARN da fila, `ReceiptHandle`,
  atributos de mensagem e atributos de sistema;
- explicar o que é **Redrive Policy** e como a DLQ recebe mensagens que
  estouraram `maxReceiveCount`;
- controlar entrega e reentrega com visibility timeout e long polling;
- confirmar com `delete_message` e devolver com `change_message_visibility`;
- diferenciar execução local no Floci da execução real na AWS;
- reconhecer filas **standard** e **FIFO**, batching e o comparativo com outros
  clientes.

<LessonFigure
    name="match"
    alt="Ferris encaixando um envelope em uma fila de serviços AWS, com destaque para a política de redrive."
    caption="No SQS o consumidor puxa, o visibility timeout esconde a mensagem e o delete confirma."
    size="small"
    align="right"
/>

O **Amazon SQS** (Simple Queue Service) é a fila de mensagens gerenciada da
AWS. Diferente do RabbitMQ, que vimos na aula 2, não há um exchange nem push do
servidor: o cliente chama `SendMessage` para enfileirar e `ReceiveMessage` para
puxar mensagens em lotes. A AWS cuida da durabilidade, da replicação entre
Availability Zones e da entrega **at-least-once** nas filas standard.

Aqui usamos o **Floci** para emular a API do SQS em `http://localhost:4566` com
credenciais dummy. O código é o mesmo que rodaria na AWS: só mudam o endpoint e
as credenciais. Veja no [índice do módulo](./index.md#obtendo-o-floci) como
baixar ou subir o Floci (Docker ou CLI) e exportar as variáveis de ambiente.

```mermaid
flowchart LR
    P[Produtor] -->|SendMessage| Q[(Fila principal<br/>catalogo-importacoes)]
    Q -->|ReceiveMessage| C[Consumidor]
    C -->|agora invisível<br/>por VisibilityTimeout| Q
    C -->|DeleteMessage = ack| F[Sai da fila]
    C -->|ChangeMessageVisibility 0 = nack| Q
    Q -.->|RedrivePolicy<br/>após maxReceiveCount| D[(DLQ<br/>catalogo-importacoes-dlq)]
```

## Elementos do SQS

Antes do código, vale conhecer os conceitos que aparecem na API. Eles explicam
por que cada chamada tem o formato que tem.

| Elemento | O que é | Para que serve |
| --- | --- | --- |
| **Queue URL** | endereço HTTP da fila, por exemplo `http://localhost:4566/000000000000/catalogo-importacoes` | é o que `SendMessage`, `ReceiveMessage` e `DeleteMessage` recebem |
| **Queue ARN** | identificador absoluto da fila (`arn:aws:sqs:us-east-1:000000000000:catalogo-importacoes`) | é o que a `RedrivePolicy` referencia; usado em IAM e políticas |
| **Message body** | conteúdo (até 1 MiB): aqui, um JSON de `Mensagem<ComandoImportacao>` | carrega o comando |
| **Message attributes** | metadados tipados (`String`, `Number`, `Binary`), até 100 por mensagem | equivalentes a headers AMQP: `correlation_id`, `tipo` |
| **System attributes** | metadados gerados pelo SQS: `ApproximateReceiveCount`, `SentTimestamp`, `MessageGroupId`, `SequenceNumber` | pedidos em `receive_message` via `message_system_attribute_names` |
| **MessageId** | identificador gerado pelo SQS no envio | logs; não use como chave de negócio |
| **ReceiptHandle** | token temporário devolvido por `ReceiveMessage` | credencial para `DeleteMessage` e `ChangeMessageVisibility` |
| **Visibility timeout** | tempo em que a mensagem recebida fica invisível para outros consumidores (padrão 30 s, máximo 12 h) | substitui o lock/push do RabbitMQ |
| **Long polling** | `WaitTimeSeconds` (até 20 s) faz o `ReceiveMessage` esperar por mensagem nova em vez de responder vazio | reduz chamadas e custo; short polling responde na hora |
| **Retenção e atraso** | `MessageRetentionPeriod` (padrão 4 dias, máximo 14 dias) e `DelaySeconds` (até 15 min) | tempo de vida e atraso inicial da mensagem |

Os atributos de fila mais usados aparecem em `QueueAttributeName`:
`VisibilityTimeout`, `MessageRetentionPeriod`, `ReceiveMessageWaitTimeSeconds`,
`DelaySeconds`, `RedrivePolicy`, `RedriveAllowPolicy`, `FifoQueue`,
`ContentBasedDeduplication`, `SqsManagedSseEnabled` e `KmsMasterKeyId`. Eles são
definidos em `CreateQueue` e alterados depois com `SetQueueAttributes`.

### Cliente AWS apontando para o Floci

O `aws-config` monta a configuração que o cliente usa. Em produção, a cadeia
padrão resolve região e credenciais (IAM role, SSO, perfil, variáveis AWS). No
Floci, passamos endpoint, região e credenciais dummy explicitamente:

```rust showLineNumbers
use aws_credential_types::Credentials;
use aws_sdk_sqs::Client;

async fn cliente() -> Client {
    let endpoint = std::env::var("AWS_ENDPOINT_URL")
        .unwrap_or_else(|_| "http://localhost:4566".to_owned());
    let config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .endpoint_url(endpoint)
        .region(aws_config::Region::new("us-east-1"))
        .credentials_provider(Credentials::new("test", "test", None, None, "floci"))
        .load()
        .await;
    Client::new(&config)
}
```

Com `AWS_ENDPOINT_URL=http://localhost:4566`, `AWS_ACCESS_KEY_ID=test`,
`AWS_SECRET_ACCESS_KEY=test` e `AWS_DEFAULT_REGION=us-east-1` exportados, o
cliente fala com o Floci. O nome `test` está versionado e é aceito pelo Floci;
na AWS ele teria de ser um par de credenciais real de IAM.

## Redrive: o que é e como funciona

**Redrive** é o mecanismo do SQS que move uma mensagem de uma fila origem para
uma **Dead Letter Queue (DLQ)** quando ela não é processada com sucesso. Ele não
é código no consumidor nem uma chamada de API: é uma **política** configurada
na fila origem por meio do atributo `RedrivePolicy`, um JSON com dois campos:

```json showLineNumbers
{
  "deadLetterTargetArn": "arn:aws:sqs:us-east-1:000000000000:catalogo-importacoes-dlq",
  "maxReceiveCount": "3"
}
```

- `deadLetterTargetArn`: ARN da fila que vai receber as mensagens. A DLQ precisa
  existir antes, estar **na mesma conta e região** da fila origem e, se a origem
  for FIFO, também precisa ser FIFO.
- `maxReceiveCount`: quantas vezes um consumidor pode receber a mensagem antes
  de ela ser movida para a DLQ (1 a 1000). Com `3`, a mensagem é processada mal
  nas tentativas 1, 2 e 3; quando o SQS percebe que ela voltaria de novo, move
  para a DLQ. Por isso o consumidor precisa continuar recebendo para o redrive
  acontecer.

O fluxo de uma mensagem problemática fica assim:

```mermaid
sequenceDiagram
    participant C as Consumidor
    participant Q as Fila principal
    participant D as DLQ
    C->>Q: ReceiveMessage
    Q-->>C: mensagem + ReceiptHandle (invisível por 30s)
    alt processou
        C->>Q: DeleteMessage(receipt_handle)
    else falhou
        C->>Q: ChangeMessageVisibility(0)
        Note over Q: volta para a fila e ApproximateReceiveCount sobe
    end
    Note over Q: ao passar de maxReceiveCount, RedrivePolicy move
    Q->>D: mensagem vai para a DLQ
```

Pontos práticos do redrive:

- **DLQ não é lixo**: é fila de investigação. Configure alarme na métrica
  `ApproximateNumberOfMessagesVisible` da DLQ e um procedimento para reprocessar
  depois de corrigir a causa. Para devolver as mensagens da DLQ para a origem
  (ou para outra fila), use o **DLQ redrive** da AWS (console, CLI
  `start-message-move-task` ou tarefa equivalente no SDK).
- **Retenção**: para filas standard, a idade da mensagem continua contando a
  partir do envio original; para FIFO, o relógio reinicia na DLQ. Configure a
  retenção da DLQ maior que a da fila origem para não perder evidência.
- **Redrive Allow Policy**: a DLQ tem o atributo `RedriveAllowPolicy` que decide
  quais filas origem podem usá-la (`allowAll`, `byQueue` com até 10 ARNs, ou
  `denyAll`). O padrão é permitir todas; restrinja em produção.
- **FIFO**: não use DLQ quando a ordem do grupo for vital, porque tirar uma
  mensagem do grupo e levá-la para a DLQ fica quebrado na sequência. Nesse caso,
  trate o erro com retry ou pare o grupo.
- **RabbitMQ**: o equivalente é a exchange de dead-letter (`x-dead-letter-exchange`)
  combinada com `nack(requeue = false)`. No RabbitMQ a decisão é do consumidor
  ao recusar; no SQS a política é do broker e depende da contagem de recebimentos.

## Criar fila, DLQ e Redrive Policy

A ordem importa: crie a DLQ, leia o ARN dela e só então crie a fila principal
com `RedrivePolicy`. O exemplo também publica uma mensagem com corpo JSON e
atributos:

<InteractiveCodeSnippet
    src="code/mod16/sqs-fila-redrive.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
fila: catalogo-importacoes (DLQ catalogo-importacoes-dlq, maxReceiveCount=3)
publicada: importacao-001 | message_id gerado=true | atributos=correlation_id,tipo
```

O que observar:

- a DLQ foi criada com `MessageRetentionPeriod` de 14 dias (`1209600` segundos),
  maior que o padrão de 4 dias da fila origem;
- `get_queue_attributes` com `QueueAttributeName::QueueArn` devolve o ARN; o
  `DeadLetterTargetArn` da `RedrivePolicy` usa exatamente esse valor;
- `VisibilityTimeout=30` na fila principal significa que uma mensagem recebida
  fica 30 segundos invisível. Em produção, ajuste para um pouco acima do tempo
  de processamento;
- o corpo é `Mensagem<ComandoImportacao>` em JSON; `correlation_id` e `tipo`
  viajam também como `message_attributes` (`DataType = String`), que é o
  equivalente aos headers AMQP para logs e rastreio;
- `send_message` devolve `MessageId` e `MD5OfMessageBody`; use o `id` do
  domínio (`importacao-001`) para idempotência, não o `MessageId` gerado.

## Consumir: long polling, ack e nack

No SQS não existe `basic_ack`: o **ack é `delete_message`** com o
`receipt_handle` recebido, e o **nack é não apagar** (deixar o visibility
timeout expirar) ou chamar `change_message_visibility` com um valor menor, como
`0`, para devolver a mensagem imediatamente. O `ApproximateReceiveCount` sobe a
cada recebimento e é o contador que a `RedrivePolicy` observa.

<InteractiveCodeSnippet
    src="code/mod16/sqs-consumidor.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
recebida: importacao-002 | valida -> delete_message
recebida: importacao-003 | tentativa 1 | preco invalido -> change_message_visibility(0)
recebida: importacao-003 | tentativa 2 | preco invalido -> change_message_visibility(0)
DLQ: importacao-003 | preco invalido
```

No exemplo, a `VisibilityTimeout` da fila principal está em `0` só para o
programa terminar rápido; em produção esse valor fica acima do tempo de
processamento. Já `wait_time_seconds(1)` é long polling curto (o máximo da AWS
é 20 s): em vez de responder vazio na hora, o `ReceiveMessage` espera até 1 s
por mensagem. A chamada de `change_message_visibility(0)` é o nack explícito;
sem ela, a mensagem voltaria só quando o visibility timeout expirasse.

- **ack** só depois de processar: apagar antes abre espaço para perda de
  mensagem se o worker cair;
- **nack por prazo**: para erro transitório, experimente devolver com um
  visibility timeout maior, como backoff, em vez de `0`;
- **poison message**: erro permanente (JSON inválido, regra violada) não deve
  ser reprocessado para sempre; deixe chegar ao `maxReceiveCount` e vá para a
  DLQ;
- **lote**: `max_number_of_messages(10)` recebe até 10 mensagens; processe cada
  uma e apague com o `receipt_handle` correspondente;
- **fluxo garantido**: a fila standard entrega **at-least-once**. Mesmo sem
  erro, a AWS não garante entrega única em todas as situações; por isso a inbox
  idempotente da aula 4 continua sendo necessária.

## Standard versus FIFO e batching

Filas **standard** têm throughput muito alto e entrega at-least-once, mas não
garantem ordem global. Filas **FIFO** têm o nome obrigatoriamente terminado em
`.fifo`, exigem o atributo `FifoQueue=true` e garantem ordem dentro de cada
`MessageGroupId`, com deduplicação por `MessageDeduplicationId` durante a
janela de 5 minutos (ou por hash do corpo quando
`ContentBasedDeduplication=true`).

```mermaid
flowchart LR
    subgraph FilaFIFO["catalogo-importacoes.fifo"]
        G1["Grupo SKU-010<br/>msg 1 → msg 2 → msg 3"]
        G2["Grupo SKU-020<br/>msg 1 → msg 2"]
    end
    P[Produtor] -->|MessageGroupId = SKU-010| G1
    P -->|MessageGroupId = SKU-020| G2
    G1 --> C1[Consumidor A]
    G2 --> C2[Consumidor B]
```

O snippet cria a fila FIFO e envia duas mensagens do mesmo grupo em um lote:

<InteractiveCodeSnippet
    src="code/mod16/sqs-fifo.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
fifo: catalogo-importacoes.fifo | enviadas=2 | falhas=0
recebida: SKU-010: primeiro
recebida: SKU-010: segundo
```

- **ordem**: mensagens com o mesmo `MessageGroupId` são entregues uma por vez,
  na ordem em que chegaram. Grupos diferentes processam em paralelo, então um
  grupo lento não bloqueia os outros;
- **deduplicação**: o SQS guarda os `MessageDeduplicationId` por 5 minutos. Um
  reenvio com o mesmo ID dentro da janela é descartado. Com
  `ContentBasedDeduplication=true`, o ID vira um hash SHA-256 do corpo (os
  atributos não entram no hash);
- **throughput**: FIFO é limitada por partição (300 transações por segundo, por
  ação, no modo padrão; lotes de 10 multiplicam a vazão de mensagens). Standard
  escala sem esse teto de ordem;
- **lote**: `send_message_batch` e `receive_message` aceitam até 10 itens, por
  isso `failed()` precisa ser verificado: o lote não é atômico e itens bons
  podem ter sido aceitos quando outro falha;
- **FIFO continua at-least-once**: a deduplicação do broker não substitui a
  inbox idempotente no banco; ela só evita reenvios duplicados na janela de
  5 minutos.

## O que muda na AWS real

| No Floci | Na AWS real |
| --- | --- |
| endpoint `http://localhost:4566` | endpoint `https://sqs.<regiao>.amazonaws.com` |
| credenciais `test`/`test` | IAM role, SSO, perfil ou variáveis reais |
| filas somem quando o container é removido | filas persistem até serem apagadas |
| conta sintética `000000000000` no ARN/URL | account ID real na URL e no ARN |
| TLS e cobrança ausentes | TLS, criptografia (SSE-SQS ou KMS), CloudWatch e custo por requisição |
| IAM opcional | IAM decide quem pode `SendMessage`, `ReceiveMessage`, `DeleteMessage` e `ChangeMessageVisibility` |

Para o código, o que muda é apenas o `aws-config`: removal de `endpoint_url` e
`credentials_provider` faz a cadeia padrão da AWS assumir. O restante
(`queue_url`, `receipt_handle`, `message_attributes`) é idêntico, porque o
Floci fala o mesmo protocolo HTTP/JSON do SQS.

## Comparativo de clientes

| Linguagem | RabbitMQ (push) | SQS (pull) | Ack manual |
| --- | --- | --- | --- |
| Rust | `lapin` 4 (`Consumer` stream) | `aws-sdk-sqs` 1.127 | `delivery.ack` / `DeleteMessage` |
| Go | `rabbitmq/amqp091-go` | `aws-sdk-go-v2/service/sqs` | `Ack`/`Nack` / `DeleteMessage` |
| Java | `com.rabbitmq:amqp-client` | `software.amazon.awssdk:sqs` | `basicAck`/`basicNack` / `deleteMessage` |
| Python | `aio-pika` (ou `pika`) | `boto3` (ou `aiobotocore`) | `basic_ack`/`basic_nack` / `delete_message` |

Em todas as linguagens o modelo se repete: no RabbitMQ o broker empurra e o
consumidor confirma no canal; no SQS o cliente puxa lotes com long polling e o
`ReceiptHandle` é a credencial temporária para apagar ou alterar a
visibilidade. O redrive também é igual em qualquer SDK: mora na
`RedrivePolicy` da fila, não no código do consumidor.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `queue does not exist` | endpoint, região ou nome errados | aponte para `:4566` e `us-east-1` |
| `InvalidAttributeValue` no Redrive | ARN inválido ou `maxReceiveCount` não numérico | leia o `QueueArn` da DLQ e monte o JSON com string |
| `InvalidParameterValue` no `CreateQueue` | fila FIFO sem `.fifo` ou sem `FifoQueue=true` | use o sufixo e o atributo juntos |
| mensagem reaparece | não chamou `delete_message` | apague com o `receipt_handle` do recebimento |
| mensagem some por um tempo | visibility timeout longo | ajuste o timeout ou chame `change_message_visibility` |
| DLQ nunca recebe | não há próxima chamada a `receive_message` | continue consumindo para o redrive acontecer |
| `ReceiptHandleExpired` | handle expirou ou foi usado depois de redelivery | use o handle do recebimento mais recente |
| lote com falha parcial | `send_message_batch` não é atômico | verifique `failed()` e reenvie só os itens falhos |
| `AccessDenied` na AWS | falta `sqs:SendMessage`/`sqs:ReceiveMessage`/`sqs:DeleteMessage` na policy | conceda as ações mínimas no recurso da fila |
| mensagem grande rejeitada | passou de 1 MiB | guarde o arquivo no S3 e envie a referência |

## Resumo

- SQS é fila gerenciada e pull-based: o consumidor chama `ReceiveMessage`, fica
  com a mensagem invisível por um visibility timeout e confirma com
  `DeleteMessage`.
- Queue URL endereça a fila; Queue ARN a identifica na `RedrivePolicy` e no IAM;
  `ReceiptHandle` é a credencial temporária do recebimento.
- **Redrive** é a política `RedrivePolicy` (`deadLetterTargetArn` +
  `maxReceiveCount`) que move para a DLQ a mensagem que estoura tentativas. A
  DLQ é uma fila de investigação e pode ser reprocessada com o DLQ redrive.
- Long polling (`WaitTimeSeconds` até 20 s) reduz respostas vazias; `change_message_visibility(0)`
  devolve a mensagem como nack.
- Standard entrega at-least-once sem ordem global; FIFO ordena por
  `MessageGroupId` e deduplica por 5 minutos, mas ainda pede consumidor
  idempotente.
- Lotes têm até 10 itens e falha parcial; o Floci fala o mesmo protocolo do SQS,
  e na AWS o `aws-config` usa endpoint e credenciais reais.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="3-sqs-floci"
/>

Com a fila funcionando, falta garantir que reentrega não duplique efeito:
[Idempotência e ordem](./4-idempotencia-correlacao-ordem.md).
