---
sidebar_position: 5
sidebar_label: 5. Shutdown e operação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Shutdown gracioso, testes e operação

## Objetivo

- cancelar o worker com `tokio_util::sync::CancellationToken`;
- parar de receber mensagens novas e drenar as que estão em voo com timeout;
- coordenar o shutdown do `axum` e do worker pelo mesmo token;
- escrever testes de integração com filas reais e reset determinístico;
- instrumentar logs e métricas de fila e definir checklist de operação.

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo ao lado de um worker que termina a tarefa antes de desligar."
    caption="Desligar bem é parte da confiabilidade: termina o que está em voo e não puxa mais nada."
    size="small"
    align="right"
/>

Em produção o processo recebe `SIGTERM` em deploy, escala ou falha de nó. Se o
worker morrer no meio de uma mensagem sem ack, o broker reentrega, o que é
seguro graças à inbox, mas gera trabalho duplicado e pode estourar timeout. O
shutdown gracioso reduz esse desperdício e evita cortar uma operação pela
metade.

## O padrão com `CancellationToken`

`CancellationToken` de `tokio-util` 0.7 é clonável e propaga cancelamento
cooperativo para todas as tasks. O fluxo:

1. sinal (`Ctrl+C` ou `SIGTERM`) chama `token.cancel()`;
2. o laço de recebimento para de pedir mensagens novas;
3. mensagens já recebidas terminam de processar e são confirmadas;
4. um timeout global limita a drenagem; passou dele, o processo encerra e o
   broker reentrega o que faltou;
5. o pool, clientes e conexões são fechados.

<InteractiveCodeSnippet
    src="code/mod16/worker-shutdown.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
inicio: 2 mensagens na fila
processando: importacao-001
sinal de parada recebido
ack: importacao-001
worker encerrado: processadas=1 restantes=1
```

Dois detalhes importam:

- `tokio::select!` com `biased;` verifica o braço de cancelamento primeiro.
  Sem viés, o runtime pode escolher a próxima mensagem mesmo com o token
  cancelado, e o worker puxa trabalho novo durante o shutdown;
- o `tokio::time::timeout` em volta do processamento garante que uma mensagem
  travada não segure o processo para sempre. No SQS, se o timeout vencer antes
  do `delete_message`, a mensagem volta quando o visibility timeout expirar.

## Coordenando `axum` e o worker

`axum` 0.8 expõe `with_graceful_shutdown`, que aceita um future resolvido para
sinalizar parada. Use o mesmo token para API e worker e espere os dois:

```rust showLineNumbers
use tokio_util::sync::CancellationToken;

let token = CancellationToken::new();
let sinal = token.clone();
tokio::spawn(async move {
    let _ = tokio::signal::ctrl_c().await;
    sinal.cancel();
});

let worker_token = token.clone();
let worker_task = tokio::spawn(async move {
    worker(rx, worker_token).await
});

let servidor = axum::serve(listener, app)
    .with_graceful_shutdown(token.cancelled());

// Encerra quando a API terminar as requisições em andamento e o worker drenar.
let (resultado_http, resultado_worker) = tokio::join!(servidor, worker_task);
resultado_http?;
resultado_worker??;
```

Se a API e o worker forem binários separados (`catalogo-api` e `worker`), cada
um escuta o próprio `SIGTERM` com o mesmo padrão; o compose/orquestrador
envia o sinal aos dois. Em `SIGTERM` (Linux), troque `ctrl_c` por
`tokio::signal::unix::signal(SignalKind::terminate())`.

## Testes de integração com fila real

Mocks de fila escondem justamente o que mais falha: visibilidade, redelivery,
redrive e delete. Teste o consumidor contra SQS (Floci) ou RabbitMQ reais em
container:

1. suba os containers no setup do CI (ou `testcontainers`);
2. entre cada teste, apague e recrie filas com nomes únicos ou faça
   `purge_queue`/`queue_purge` e limpe o banco;
3. use `#[sqlx::test]`, que cria um banco temporário e roda as migrations por
   teste, para isolar a inbox e os produtos;
4. injete endpoint, credenciais e URL do banco por variável de ambiente, sem
   credencial de produção.

```rust showLineNumbers
#[sqlx::test(migrations = "./migrations")]
async fn mensagem_reentregue_nao_duplica_efeito(pool: PgPool) {
    // 1. envia a mesma mensagem duas vezes na fila de teste;
    // 2. consome e processa as duas entregas;
    // 3. confirma 1 linha em mensagens_processadas e o produto uma vez.
    let total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM mensagens_processadas")
            .fetch_one(&pool)
            .await
            .expect("contar inbox");
    assert_eq!(total, 1);
}
```

Para o cenário de DLQ, reduza `maxReceiveCount` para 2, receba sem apagar,
devolva a visibilidade com `change_message_visibility(0)` e verifique a
mensagem na fila morta. Para shutdown, envie duas mensagens, cancele o token
durante a primeira, aguarde o worker e confirme que a segunda continua na
fila. Evite `sleep` cego: use `Notify`/canal para saber quando o
processamento começou.

## Logs, métricas e saúde

Log mínimo do worker: `mensagem_id`, `correlation_id`, `tipo`, tentativa,
resultado (`ack`, `retry`, `dlq`) e duração. Não logue corpo inteiro com dados
pessoais.

Métricas que valem alerta:

| Métrica | Por que importa |
| --- | --- |
| profundidade da fila (mensagens visíveis) | acúmulo indica worker lento ou parado |
| mensagens em voo / não visíveis | excesso sugere timeout ou processamento travado |
| idade da mensagem mais antiga | mostra latência real, não só volume |
| profundidade da DLQ | qualquer aumento exige investigação |
| taxa de ack, retry e falha | distingue erro transitório de regressão |

No SQS, `GetQueueAttributes` devolve `ApproximateNumberOfMessages`,
`ApproximateNumberOfMessagesNotVisible` e `ApproximateNumberOfMessagesDelayed`;
no RabbitMQ, use a API de management (`/api/queues`) ou `queue_declare` passivo
para `message_count` e `consumer_count`. Healthcheck da API: `/health/live`
responde sem tocar dependências; `/health/ready` verifica pool do Postgres e,
se fizer sentido, conectividade com o broker.

## Checklist de operação

- [ ] worker com prefetch/visibilidade compatíveis com o tempo médio de
      processamento;
- [ ] DLQ configurada e monitorada, com procedimento de reprocessamento;
- [ ] shutdown com `CancellationToken`, parada de recebimento e timeout de
      drenagem;
- [ ] inbox transacional e chave de idempotência estável;
- [ ] `correlation_id` presente em logs de API e worker;
- [ ] testes de integração repetíveis contra fila real e banco isolado;
- [ ] alarme de profundidade e idade da fila, além da DLQ;
- [ ] credenciais e endpoints por ambiente, sem segredo no repositório.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| worker continua puxando após sinal | `select!` sem `biased;` | coloque o braço de cancelamento primeiro |
| mensagem perdida no shutdown | processo encerra antes do ack | aguarde a task do worker com timeout |
| shutdown trava para sempre | mensagem em voo sem timeout | limite o processamento e a drenagem com `timeout` |
| testes interferem entre si | mesma fila e mesmo banco | recrie/purge filas e use `#[sqlx::test]` |
| teste instável com `sleep` | tempo fixo curto demais | sincronize com `Notify` ou polling limitado |
| DLQ enche em silêncio | nenhuma métrica/alarme | monitore profundidade da DLQ e alerte |
| healthcheck derruba tudo em cascata | readiness acoplado a dependência instável | separe liveness de readiness |

## Resumo

- `CancellationToken` propaga parada cooperativa para API e worker; com
  `biased;` o worker para de receber antes de puxar nova mensagem.
- Mensagens em voo terminam com ack dentro de um timeout; o resto fica para
  redelivery.
- `axum::serve(...).with_graceful_shutdown(token.cancelled())` coordena o HTTP
  com o mesmo sinal.
- Testes de fila real precisam de reset de filas e banco isolado, como
  `#[sqlx::test]`.
- Operação exige logs com correlação, métricas de profundidade/idade/DLQ e
  healthchecks separados.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="5-shutdown-testes-operacao"
/>

Agora junte tudo no laboratório com SQS via Floci: [Laboratório](./6-laboratorio.md).
