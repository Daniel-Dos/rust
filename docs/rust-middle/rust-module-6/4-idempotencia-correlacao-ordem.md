---
sidebar_position: 4
sidebar_label: 4. Idempotência e ordem
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Idempotência, correlation id e ordem

## Objetivo

- aceitar que at-least-once entrega duplicatas e projetar o consumidor para
  isso;
- gravar uma inbox (`mensagens_processadas`) na mesma transação do efeito;
- propagar `correlation_id` do contrato para headers/atributos e para o
  `tracing`;
- tratar poison messages, retry com backoff e o momento de mandar para a DLQ;
- escolher estratégias de ordem no RabbitMQ e no SQS sem confundir com
  exactly-once.

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave junto de um livro de registros, representando a inbox que registra mensagens já processadas."
    caption="O efeito só acontece uma vez porque a inbox e o banco confirmam juntos."
    size="small"
    align="right"
/>

A frase "o broker garante exactly-once" costuma esconder um recorte: o broker
pode deduplicar uma publicação ou uma entrega, mas não conhece o efeito no seu
banco, na API externa ou no arquivo. A garantia prática é **at-least-once com
consumidor idempotente**: a mesma mensagem pode chegar duas vezes e o segundo
processamento não muda o resultado.

## Inbox na mesma transação do efeito

A tabela de inbox registra o identificador da mensagem (ou uma chave natural
como `sku` + versão) como chave primária. A regra é:

1. abra a transação;
2. insira o `mensagem_id` com `ON CONFLICT DO NOTHING RETURNING mensagem_id`;
3. se nada voltou, a mensagem já foi processada: faça commit e reconheça sem
   repetir o efeito;
4. se voltou, aplique o efeito na mesma transação e faça commit.

Se o efeito falhar, o rollback desfaz também o registro da inbox, então a
reentrega processa de novo. Se o commit acontecer e o ack falhar, a reentrega
encontra o registro e não duplica o efeito.

```sql showLineNumbers
-- migrations/0003_criar_mensagens_processadas.sql
CREATE TABLE mensagens_processadas (
    mensagem_id TEXT PRIMARY KEY,
    processada_em TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

<InteractiveCodeSnippet
    src="code/mod16/consumidor-idempotente.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
 INFO importacao processada mensagem_id=importacao-100 correlation_id=req-2026-100 sku=SKU-020
primeira entrega: processada=true
segunda entrega: processada=false
produto: SKU-020 | Tênis | 12990 centavos
inbox: 1 registro
```

Use `mensagem_id` estável gerado pelo produtor (não o `MessageId` aleatório do
SQS) quando a mesma operação de negócio puder ser republicada. Para comandos
derivados de um recurso, uma chave natural como `(tipo, sku, versao)` também
funciona e evita depender de UUID.

## Correlation id e tracing

O `correlation_id` nasce na requisição HTTP (`POST /importacoes` cria um id ou
reaproveita o `X-Request-Id`) e acompanha a mensagem:

- no corpo, dentro de `Mensagem`;
- no header AMQP (`BasicProperties::with_correlation_id`) ou no atributo SQS
  (`correlation_id`);
- nos logs do worker, como campo estruturado.

```rust showLineNumbers
let span = tracing::info_span!(
    "consumir_importacao",
    mensagem_id = %mensagem.id,
    correlation_id = %mensagem.correlation_id,
);
let _guard = span.enter();

tracing::info!(sku = %mensagem.payload.sku, "importacao processada");
```

No `tracing`, campos aparecem em qualquer formato de saída (texto ou JSON) sem
concatenar string. No SQS, leia o atributo no recebimento com
`message_attribute_names("All")`; no RabbitMQ, leia
`delivery.properties.correlation_id()`. Se o header faltar, use o id do corpo
e registre um aviso em vez de inventar outro id silenciosamente.

## Poison message, retry e backoff

Separe dois tipos de erro:

| Erro | Exemplo | Ação |
| --- | --- | --- |
| Transitório | timeout de rede, banco indisponível, deadlock | devolver para redelivery com backoff |
| Permanente | JSON inválido, campo obrigatório ausente, regra violada | não repetir; enviar para DLQ |

Retry imediato em loop consome CPU e derruba o banco. Use backoff exponencial
com jitter e limite de tentativas: no consumo, aplique `tokio::time::sleep`
antes de devolver a mensagem (ou use delay/TTL no RabbitMQ e `DelaySeconds` no
SQS). Ao estourar o limite, mande para a DLQ:

- RabbitMQ: `nack` com `requeue = false` e DLX configurada na fila;
- SQS: não apague nem altere a visibilidade; o redrive faz o envio após
  `maxReceiveCount`.

Erro permanente nunca deve voltar para a fila principal. Registre
`mensagem_id`, `correlation_id` e o motivo no log e confirme a ida para a DLQ.

## Ordem das mensagens

Ordem não sai de graça em fila com vários consumidores. As opções práticas:

- **RabbitMQ single active consumer:** declare a fila com
  `x-single-active-consumer = true` (via `FieldTable`), ou rode um consumidor
  por fila. Só um consumidor recebe por vez; se ele cair, outro assume. A fila
  continua entregando em ordem para o consumidor ativo, mas não há paralelismo
  dentro dela.
- **SQS FIFO:** `MessageGroupId` define a unidade de ordem. Mensagens do mesmo
  grupo são entregues em ordem e uma por vez; grupos diferentes processam em
  paralelo. `MessageDeduplicationId` (ou `ContentBasedDeduplication`) evita
  duplicata na janela de 5 minutos.
- **Chave de partição própria:** se a ordem importa por SKU, use o SKU como
  `MessageGroupId`; em RabbitMQ, crie uma fila por partição ou aceite uma
  fila por consumidor.

Mesmo com ordem garantida na entrega, o consumidor ainda precisa ser
idempotente: uma reentrega pode chegar depois de um timeout.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| efeito duplicado na reentrega | inbox fora da transação do efeito | registre e aplique o efeito no mesmo `tx` |
| inbox cresce e trava no primeiro | `ON CONFLICT DO NOTHING` sem `RETURNING` | use `RETURNING` e trate `None` como duplicata |
| mensagem processada e perdida | commit do efeito sem ack e sem inbox | sempre gravar inbox antes/dentro do commit |
| correlation id ausente nos logs | não propagou header/atributo | leia da mensagem e use campo do `tracing` |
| poison message em loop | erro permanente com retry infinito | diferencie erro e limite tentativas ou mande para DLQ |
| DLQ com mensagens repetidas | retry sem backoff | backoff exponencial com jitter e limite |
| ordem quebrada em fila standard | vários consumidores e entrega fora de ordem | use single active consumer ou FIFO com grupo |
| FIFO deduplica e achou que bastava | broker deduplica entrega, não efeito | mantenha a inbox no consumidor |

## Resumo

- At-least-once significa duplicata possível; idempotência é do consumidor.
- Inbox e efeito ficam na mesma transação: commit juntos ou rollback juntos.
- `mensagem_id` deve ser estável; `correlation_id` viaja do HTTP ao broker e
  vira campo do `tracing`.
- Erro transitório usa retry com backoff; erro permanente vai para a DLQ.
- Ordem exige single active consumer no RabbitMQ ou `MessageGroupId` em FIFO
  no SQS, e continua combinada com idempotência.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="4-idempotencia-correlacao-ordem"
/>

Falta encerrar o worker sem perder mensagem em voo e testar isso de verdade:
[Shutdown e operação](./5-shutdown-testes-operacao.md).
