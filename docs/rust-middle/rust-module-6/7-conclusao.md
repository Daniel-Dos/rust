---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 06

Você começou com `POST /importacoes` fazendo validação e acesso ao banco no
ciclo da requisição. Terminou com um fluxo assíncrono: a API publica um comando
com `Mensagem<ComandoImportacao>`, o worker consome do broker, grava a inbox e
o efeito na mesma transação e confirma com ack. Quando algo falha, o modelo de
entrega decide o que muda: reentrega para erro transitório, DLQ para mensagem
venenosa, `CancellationToken` para desligar sem cortar trabalho em voo.

## O que você aprendeu

- Fila desacopla produtor e consumidor; competing consumers dividem a mesma
  fila e ordem exige cuidado extra.
- Ack depois do processamento dá **at-least-once**; duplicatas são esperadas.
  "Exactly-once" de ponta a ponta não é um botão do broker: você obtém o efeito
  único com at-least-once mais consumidor idempotente. `basic_nack` com
  `requeue=false` e Redrive Policy limitam poison messages e as levam para a
  DLQ.
- Comandos pedem ação; eventos anunciam fato. O envelope `Mensagem` carrega
  `id`, `correlation_id`, `tipo` e `payload` com `serde`.
- RabbitMQ é push: `lapin` 4 usa `Connection`, `Channel` e `Consumer` stream;
  publisher confirm exige `confirm_select` e duas esperas no `basic_publish`;
  `basic_qos` limita prefetch; a fila durável declara `x-dead-letter-exchange`
  para a DLX.
- SQS é pull: `aws-config` com endpoint do Floci e credenciais `test`;
  `VisibilityTimeout`, `RedrivePolicy` com `deadLetterTargetArn` e
  `maxReceiveCount`, long polling, `delete_message` como ack e
  `change_message_visibility(0)` como nack; FIFO usa `MessageGroupId` e
  `MessageDeduplicationId`; lotes têm até 10 itens e falha parcial em
  `failed()`.
- Idempotência: inbox `mensagens_processadas` com
  `ON CONFLICT DO NOTHING RETURNING` na **mesma transação** do efeito;
  `correlation_id` viaja do HTTP a headers/atributos e vira campo do `tracing`.
- Shutdown: `tokio_util::sync::CancellationToken` com `select!` e `biased;`
  para de receber antes de puxar nova mensagem; o in-flight termina com
  timeout; `axum` compartilha o token em `with_graceful_shutdown`; testes contra
  fila real recriam filas e isolam o banco.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que <code>basic_nack(requeue = true)</code> em erro permanente causa problema?</summary>

Porque a mensagem volta para a mesma fila e será entregue de novo
indefinidamente. Uma mensagem venenosa (JSON inválido, regra violada) nunca
passa, então o consumidor gira em loop quente consumindo CPU e atrasando as
mensagens válidas. Erro permanente deve usar `requeue = false` com DLX
configurada, ou retry com limite e backoff antes de mandar para a DLQ.

</details>

<details>
<summary>2. Qual é a diferença entre publisher confirm e ack do consumidor?</summary>

Publisher confirm confirma que o **broker aceitou e persistiu** a publicação
(retorno de `basic_publish` após `confirm_select`), garantindo que a mensagem
chegou à fila. Ack do consumidor (`delivery.ack` ou `delete_message`) confirma
que o **consumidor processou e pode descartar** a mensagem. São duas
confirmações independentes em pontos diferentes do fluxo.

</details>

<details>
<summary>3. No SQS, o que acontece entre <code>receive_message</code> e <code>delete_message</code>?</summary>

A mensagem fica invisível para outros consumidores pelo `VisibilityTimeout`.
Se o processamento der certo, `delete_message` com o `ReceiptHandle` remove a
mensagem de vez. Se o worker cair ou não apagar, o timeout expira e a mensagem
volta a estar visível; cada recebimento incrementa o
`ApproximateReceiveCount`, e ao passar de `maxReceiveCount` a Redrive Policy
move a mensagem para a DLQ.

</details>

<details>
<summary>4. Por que a inbox precisa ficar na mesma transação do efeito?</summary>

Para que commit e rollback cubram os dois juntos. Se a inbox fosse gravada
antes e o efeito falhasse, a reentrega veria a mensagem como "já processada" e
não aplicaria o efeito (perda). Se o efeito fosse gravado e a inbox não, a
reentrega duplicaria o efeito. Na mesma transação, `ON CONFLICT DO NOTHING
RETURNING` só devolve linha quando é a primeira vez; a reentrega faz commit sem
repetir o efeito.

</details>

<details>
<summary>5. Quando usar <code>MessageGroupId</code> em SQS FIFO e por que a inbox continua necessária?</summary>

`MessageGroupId` define a unidade de ordem: mensagens do mesmo grupo são
entregues uma por vez e em ordem, enquanto grupos diferentes processam em
paralelo. Use o SKU ou outro id de entidade quando a ordem entre mensagens
daquela entidade importa. A inbox continua necessária porque FIFO garante
ordem e deduplicação na entrega do broker, não no seu efeito: uma reentrega
após timeout ou falha entre commit e delete ainda pode chegar.

</details>

<details>
<summary>6. Por que o shutdown precisa de <code>biased;</code> no <code>select!</code>?</summary>

Sem `biased;`, o `select!` escolhe aleatoriamente entre braços prontos; com o
token já cancelado e uma mensagem disponível na fila, poderia escolher
`receive_message` e puxar trabalho novo durante o shutdown. Com `biased;`, o
braço `token.cancelled()` é checado primeiro e o laço sai antes de receber. A
mensagem em voo termina porque o cancelamento só é verificado no topo do
próximo laço, e um `timeout` limita quanto tempo esperar por ela.

</details>

<details>
<summary>7. O que o Floci emula e por que RabbitMQ sobe em container separado?</summary>

O Floci emula serviços AWS (SQS e SNS em `:4566`) com credenciais dummy e
região `us-east-1`. Ele **não emula RabbitMQ**; por isso o `compose.yaml` sobe
RabbitMQ 4 management em um container próprio (`rabbitmq:4-management-alpine`),
com AMQP em `5672` e management em `15672`. No código, o RabbitMQ fala AMQP via
`lapin` e o SQS fala HTTP via `aws-sdk-sqs` apontando para `:4566`.

</details>

<details>
<summary>8. Quais métricas de fila merecem alerta na operação do worker?</summary>

Profundidade de mensagens visíveis (crescimento indica worker lento ou parado),
mensagens em voo/não visíveis (pode indicar timeout ou processamento travado),
idade da mensagem mais antiga (latência real, não só volume), profundidade da
DLQ (qualquer aumento exige investigação) e taxa de ack/retry/falha. No SQS
use `GetQueueAttributes`; no RabbitMQ, a API de management ou
`queue_declare` passivo.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os snippets com Postgres, RabbitMQ e Floci;
- [ ] diferencio at-least-once, at-most-once e exactly-once efetivo;
- [ ] sei explicar ack, nack, redelivery, poison message e DLQ nos dois brokers;
- [ ] declaro topologia durável no RabbitMQ e confirmo publicações com publisher
      confirm;
- [ ] crio fila e DLQ no SQS com Redrive Policy e uso long polling e
      visibility timeout;
- [ ] confirmo com `delete_message` e devolvo com
      `change_message_visibility(0)`;
- [ ] sei quando usar FIFO e o papel de `MessageGroupId`;
- [ ] implemento a inbox na mesma transação do efeito;
- [ ] propago `correlation_id` do HTTP ao broker e aos logs do worker;
- [ ] coordeno shutdown com `CancellationToken`, `biased;` e timeout de
      drenagem;
- [ ] escrevo testes repetíveis contra fila real e banco isolado;
- [ ] completei o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `NotRequested` no publisher confirm | faltou `confirm_select` ou o segundo `.await` |
| `PRECONDITION_FAILED - inequivalent arg` | fila já existe com outros argumentos; apague em dev ou versione |
| `queue does not exist` no Floci | endpoint, região ou nome errados; use `:4566` e `us-east-1` |
| `InvalidAttributeValue` no Redrive Policy | leia o `QueueArn` da DLQ e monte o JSON como string |
| mensagem reaparece ou some por um tempo | não chamou `delete_message` ou visibility timeout inadequado |
| `ApproximateReceiveCount` ausente | peça o atributo em `message_system_attribute_names` |
| duplicata com efeito repetido | inbox fora da transação ou `ON CONFLICT` sem `RETURNING` |
| worker puxa mensagem durante shutdown | `select!` sem `biased;` ou timeout de drenagem ausente |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-6"
    moduleName="Módulo 06: Mensageria com RabbitMQ e SQS"
/>

## O que vem depois

O [Módulo 07: Segurança](../rust-module-7/index.md) aplica validação de entrada,
segredos por ambiente, autenticação e autorização, auditoria de dependências e
logs sem PII no `catalogo-api`. Siga para o módulo 07 e depois para o
[Módulo 08: Performance e profiling](../rust-module-8/index.md). Ao final, o
[projeto final opcional](../projeto-final.md) integra tudo em produção.
Consulte também a [ementa](../conteudo.md), a
[estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
