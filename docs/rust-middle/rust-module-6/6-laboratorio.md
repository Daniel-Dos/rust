---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: fila, idempotência e shutdown no `catalogo-api`

<div className="row">
<div className="col">

**Objetivo:** colocar a importação do catálogo em uma fila SQS no Floci,
consumir com ack/nack e DLQ, gravar inbox no Postgres e encerrar o worker com
shutdown gracioso em quatro etapas cumulativas.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, entre uma fila SQS emulada e um banco Postgres, anotando mensagens processadas."
    caption="Quatro etapas reais: Floci para SQS, Postgres para a inbox e Docker para validar."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Fundamentos e brokers](./1-fundamentos-brokers.md): ack, nack, DLQ, contrato;
- [RabbitMQ com lapin](./2-rabbitmq-lapin.md): topologia, prefetch, DLX;
- [SQS com Floci](./3-sqs-floci.md): filas, Redrive Policy, visibilidade;
- [Idempotência e ordem](./4-idempotencia-correlacao-ordem.md): inbox,
  correlation id;
- [Shutdown e operação](./5-shutdown-testes-operacao.md): token, drenagem,
  testes.

```mermaid
flowchart LR
    API["POST /importacoes"] -->|SendMessage| Q[(SQS<br/>catalogo-importacoes)]
    Q -->|ReceiveMessage| W[Worker]
    W -->|inbox + upsert na mesma transação| DB[(Postgres)]
    W -->|DeleteMessage = ack| Q
    Q -.->|RedrivePolicy| DLQ[(DLQ)]
```

Os exemplos **não rodam no Playground**: precisam de Postgres e Floci reais.
Suba os containers (ou use o `compose.yaml` do índice do módulo). Se preferir,
o container do Floci pode ser criado pelo CLI `floci start`; veja as opções em
[Obtendo o Floci](./index.md#obtendo-o-floci). Aqui usamos `docker run` direto:

```bash showLineNumbers
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

docker run --name catalogo-floci -d \
  -e AWS_ACCESS_KEY_ID=test \
  -e AWS_SECRET_ACCESS_KEY=test \
  -e AWS_DEFAULT_REGION=us-east-1 \
  -p 4566:4566 floci/floci:latest

export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
export AWS_ENDPOINT_URL=http://localhost:4566
export AWS_ACCESS_KEY_ID=test
export AWS_SECRET_ACCESS_KEY=test
export AWS_DEFAULT_REGION=us-east-1
```

Aplique o schema do Módulo 04 (`produtos` e `pedidos`) e crie a inbox:

```sql showLineNumbers
CREATE TABLE IF NOT EXISTS produtos (
    sku TEXT PRIMARY KEY,
    nome TEXT NOT NULL,
    preco_centavos BIGINT NOT NULL
        CONSTRAINT produtos_preco_positivo CHECK (preco_centavos > 0),
    estoque INTEGER NOT NULL DEFAULT 0
        CONSTRAINT produtos_estoque_nao_negativo CHECK (estoque >= 0),
    tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS mensagens_processadas (
    mensagem_id TEXT PRIMARY KEY,
    processada_em TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

Crie uma crate de exercício com as dependências:

```toml showLineNumbers
[package]
name = "mod6-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "time", "sync"] }
tokio-util = "0.7"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
aws-config = "1.15"
aws-sdk-sqs = "1.127"
aws-credential-types = "1"
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "macros", "json", "migrate",
] }
```

Copie cada código inicial para `src/bin/passo-N.rs`, resolva e rode:

```bash showLineNumbers
cargo run --bin passo-1
```

Os quatro passos recriam as próprias filas e apagam apenas os dados de teste
que usam, então podem ser executados várias vezes com a mesma saída. As
soluções imprimem exatamente a **saída esperada**; o código inicial só avisa
que ainda falta implementar.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-6" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Publicar e consumir" default>

  **Objetivo:** criar filas principal e DLQ no Floci, publicar
  `Mensagem<ComandoImportacao>` e consumir apagando a mensagem.

  **Tarefas:**

  1. Monte um `SqsClient` apontando para `AWS_ENDPOINT_URL` (ou
     `http://localhost:4566`) com região `us-east-1` e credenciais `test`.
  2. Recrie a fila `lab1-importacoes-dlq` e, depois, `lab1-importacoes` com
     `VisibilityTimeout=10` e `RedrivePolicy` com `maxReceiveCount=3`.
  3. Publique a mensagem `lab-001` com atributo `correlation_id`.
  4. Receba com long polling, faça `delete_message` e confirme que uma nova
     chamada a `receive_message` retorna vazio.

  **Dica:** leia o `QueueArn` da DLQ com `get_queue_attributes` antes de montar
  o JSON da Redrive Policy. O `ReceiptHandle` muda a cada recebimento; use o
  do próprio `Message` para apagar.

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-1-publicar-consumir.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  fila criada: lab1-importacoes (DLQ lab1-importacoes-dlq)
  mensagem publicada: lab-001
  mensagem recebida: lab-001 | SKU-030 | Mouse | 8990 centavos
  ack: delete_message executado
  fila vazia apos ack: true
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-1-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Ack, nack e DLQ">

  **Objetivo:** confirmar mensagem válida, devolver a mensagem venenosa para
  redelivery e observar o redrive para a DLQ após `maxReceiveCount=2`.

  **Tarefas:**

  1. Crie `lab2-importacoes-dlq` e `lab2-importacoes` com
     `VisibilityTimeout=0` e `maxReceiveCount=2`.
  2. Envie `lab-201` válida: receba, processe e apague com `delete_message`.
  3. Envie `lab-202` com preço zero: receba, não apague e chame
     `change_message_visibility(0)` para devolver à fila.
  4. Depois de duas tentativas, continue recebendo da fila principal até ela
     ficar vazia e confirme que `lab-202` chegou à DLQ.

  **Dica:** leia `ApproximateReceiveCount` com
  `message_system_attribute_names`. O redrive acontece na chamada seguinte a
  `receive_message` depois de estourar o contador, não no `change_message_visibility`.

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-2-ack-dlq.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  recebida: lab-201 | valida -> ack (delete_message)
  recebida: lab-202 | tentativa 1 | nack (change_message_visibility 0)
  recebida: lab-202 | tentativa 2 | nack (change_message_visibility 0)
  redrive: lab-202 | DLQ apos maxReceiveCount=2
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-2-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Idempotência e correlação">

  **Objetivo:** consumir a mesma mensagem duas vezes sem duplicar o efeito e
  propagar o `correlation_id` do atributo SQS.

  **Tarefas:**

  1. Crie `lab3-importacoes` com `VisibilityTimeout=0` e envie `lab-100` com
     o atributo `correlation_id=req-lab-100`.
  2. Leia o `correlation_id` dos atributos da mensagem recebida.
  3. Na função `processar`, abra a transação, grave o `mensagem_id` em
     `mensagens_processadas` com `ON CONFLICT DO NOTHING RETURNING` e, só se
     a linha foi inserida, faça o upsert em `produtos`.
  4. Receba a primeira entrega, processe sem apagar, deixe a mensagem voltar
     (visibility timeout zero) e processe a segunda entrega. A segunda deve
     retornar `false`; aí sim apague a mensagem.

  **Dica:** se `INSERT ... ON CONFLICT ... RETURNING` não devolver linha,
  `fetch_optional` vira `None`, que significa "já processada". Inbox e upsert
  precisam compartilhar o mesmo `Transaction`; usar `&mut *tx` nos dois.

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-3-idempotencia.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  mensagem recebida: lab-100 | correlation=req-lab-100
  entrega 1: processada=true
  reentrega: processada=false (duplicada)
  produto: SKU-040 | Monitor | 79990 centavos
  inbox: 1 registro
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-3-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Shutdown gracioso">

  **Objetivo:** parar de receber novas mensagens com `CancellationToken`,
  drenar a mensagem em voo e provar que a próxima continua na fila.

  **Tarefas:**

  1. Crie `lab4-importacoes` com `VisibilityTimeout=30` e envie `lab-401` e
     `lab-402`.
  2. No worker, faça `tokio::select!` com `biased;` entre `token.cancelled()` e
     `receive_message`. Ao receber, avise `Notify`, processe com a inbox,
     apague a mensagem e imprima o ack.
  3. No `main`, espere o `Notify`, imprima o sinal de parada, cancele o token e
     aguarde a task do worker.
  4. Confira no banco que só `SKU-041` foi gravado e receba da fila a mensagem
     restante `lab-402` (a que não foi puxada antes do cancelamento).

  **Dica:** sem `biased;`, o `select!` pode escolher uma nova mensagem mesmo
  com o token cancelado. A mensagem em voo termina porque o cancelamento é
  verificado apenas no topo do laço; não coloque o `select!` dentro do
  processamento.

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-4-shutdown.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  processando: lab-401
  sinal de parada recebido
  ack: lab-401
  worker encerrado: processadas=1
  produtos no banco: SKU-041
  mensagem restante na fila: lab-402
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod16/lab/passo-4-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] cada passo compila sem warnings e roda sem intervenção;
- [ ] a saída é **exatamente** a esperada em execuções repetidas;
- [ ] o passo 1 apaga a mensagem e a fila fica vazia;
- [ ] o passo 2 devolve a mensagem venenosa duas vezes e a encontra na DLQ;
- [ ] o passo 3 grava 1 linha na inbox e 1 produto mesmo com duas entregas;
- [ ] o passo 3 propaga o `correlation_id` lido do atributo SQS;
- [ ] o passo 4 processa e confirma `lab-401` antes de encerrar, deixando
      `lab-402` na fila;
- [ ] nenhuma solução depende de `sleep` cego para sincronizar shutdown;
- [ ] as filas de teste são recriadas ou limpas a cada execução.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| `queue does not exist` | Floci fora do ar ou endpoint errado | confira `:4566`, região e credenciais `test` |
| mensagem não chega à DLQ | falta chamar `receive_message` de novo | insista na fila principal após `maxReceiveCount` |
| `ApproximateReceiveCount` ausente | não pediu o atributo no receive | use `message_system_attribute_names` |
| segunda entrega duplica produto | inbox fora da transação ou sem `RETURNING` | registre a inbox e faça upsert no mesmo `tx` |
| `column "mensagem_id" does not exist` | tabela inbox não criada | aplique a migration da inbox |
| worker puxa `lab-402` após cancelar | `select!` sem `biased;` | coloque o cancelamento primeiro |
| passo 4 trava | worker nunca recebe a mensagem | confira URL, visibilidade e filtro de erro |
| saída muda entre execuções | fila acumulada de rodada anterior | recrie as filas no início de cada passo |

## Aplicando no `catalogo-api`

No workspace real, o laboratório vira o binário `worker` ao lado da API,
compartilhando `catalogo-core`, o pool do Postgres e a configuração tipada:

```text
catalogo/
├── Cargo.toml
└── crates/
    ├── catalogo-core/        # Produto, ComandoImportacao, portas
    └── catalogo-api/
        ├── Cargo.toml
        └── src/
            ├── main.rs       # composition root da API
            ├── bin/
            │   └── worker.rs # composition root do worker
            ├── api.rs        # POST /importacoes publica o comando
            ├── fila.rs       # SqsPublicador, SqsConsumidor, topologia
            └── repo.rs       # PostgresProdutoRepository + inbox
```

O `compose.yaml` final sobe a infraestrutura e os dois processos:

```yaml showLineNumbers
services:
  db:
    image: postgres:17-alpine
    environment:
      POSTGRES_DB: catalogo
      POSTGRES_USER: catalogo
      POSTGRES_PASSWORD: catalogo
    ports:
      - "5432:5432"
    volumes:
      - catalogo-pg:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U catalogo -d catalogo"]
      interval: 5s
      timeout: 3s
      retries: 10

  rabbitmq:
    image: rabbitmq:4-management-alpine
    environment:
      RABBITMQ_DEFAULT_USER: catalogo
      RABBITMQ_DEFAULT_PASS: catalogo
    ports:
      - "5672:5672"
      - "15672:15672"

  floci:
    image: floci/floci:latest
    environment:
      AWS_ACCESS_KEY_ID: test
      AWS_SECRET_ACCESS_KEY: test
      AWS_DEFAULT_REGION: us-east-1
    ports:
      - "4566:4566"

  api:
    build: .
    command: ["catalogo-api"]
    environment:
      DATABASE_URL: postgres://catalogo:catalogo@db:5432/catalogo
      AMQP_ADDR: amqp://catalogo:catalogo@rabbitmq:5672/%2f
      AWS_ENDPOINT_URL: http://floci:4566
      AWS_ACCESS_KEY_ID: test
      AWS_SECRET_ACCESS_KEY: test
      AWS_DEFAULT_REGION: us-east-1
    ports:
      - "3000:3000"
    depends_on:
      db:
        condition: service_healthy

  worker:
    build: .
    command: ["worker"]
    environment:
      DATABASE_URL: postgres://catalogo:catalogo@db:5432/catalogo
      AWS_ENDPOINT_URL: http://floci:4566
      AWS_ACCESS_KEY_ID: test
      AWS_SECRET_ACCESS_KEY: test
      AWS_DEFAULT_REGION: us-east-1
    depends_on:
      db:
        condition: service_healthy

volumes:
  catalogo-pg:
```

`POST /importacoes` não processa o arquivo: valida, gera `mensagem_id` e
`correlation_id`, publica o comando e responde `202 Accepted`.

```rust showLineNumbers
#[derive(Serialize, Deserialize)]
struct ComandoImportacao {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

async fn criar_importacao(
    State(state): State<AppState>,
    Json(dto): Json<CriarImportacaoDto>,
) -> Result<(StatusCode, Json<ImportacaoAceita>), ApiError> {
    let comando = dto.validar()?;
    let mensagem = Mensagem {
        id: format!("importacao-{}", Uuid::new_v4()),
        correlation_id: dto.correlation_id,
        tipo: "importacao.criada".to_owned(),
        payload: comando,
    };
    state.publicador.publicar(&mensagem).await?;
    Ok((StatusCode::ACCEPTED, Json(ImportacaoAceita { id: mensagem.id })))
}
```

`fila.rs` implementa as portas do núcleo com `aws-sdk-sqs`, e o binário
`worker` monta o grafo e roda o laço com cancelamento:

```rust showLineNumbers
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::carregar()?;
    let pool = PgPool::connect(config.database_url.revelar()).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let sqs = cliente_sqs(&config).await;
    let fila = preparar_topologia(&sqs, "catalogo-importacoes").await?;
    let token = CancellationToken::new();
    let sinal = token.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        sinal.cancel();
    });

    consumir(sqs, fila, pool, token).await
}
```

Para rodar localmente: `cargo run --bin worker` depois de
`cargo run --bin catalogo-api` (ou os dois via `docker compose up --build`).
Publique com:

```bash showLineNumbers
curl -i -X POST http://localhost:3000/importacoes \
  -H 'content-type: application/json' \
  -H 'x-request-id: req-2026-001' \
  -d '{"sku":"SKU-010","nome":"Boné","precoCentavos":3590}'
```

Checklist da integração:

- [ ] `POST /importacoes` devolve `202` sem tocar em `produtos`;
- [ ] o worker consome com long polling, inbox transacional e `delete_message`;
- [ ] a topologia (fila principal e DLQ) é criada na subida e é idempotente;
- [ ] `cargo run --bin worker` encerra limpo com `Ctrl+C`, sem perder a
      mensagem em voo;
- [ ] `cargo test` roda os cenários de reentrega, DLQ e shutdown contra
      containers reais ou Floci no CI.

## Desafio extra (opcional)

1. Troque a fila standard por uma `.fifo` com `MessageGroupId = sku` e
   `MessageDeduplicationId = mensagem.id` e compare o comportamento com duas
   mensagens do mesmo SKU enviadas fora de ordem.
2. Adicione um endpoint `POST /importacoes/{id}/retry` que reenvia as
   mensagens da DLQ para a fila principal depois de uma correção, registrando
   quem pediu o reprocessamento.
3. Instrumente o worker com `tracing` em JSON e um contador de mensagens em
   voo; exponha `/metrics` no formato Prometheus e escreva um alerta para DLQ
   maior que zero.

<LessonComplete
    moduleId="rust-middle-module-6"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
