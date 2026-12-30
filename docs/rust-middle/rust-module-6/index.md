---
sidebar_position: 0
sidebar_label: Mensageria
pagination_label: 'Trilha intermediária: Módulo 06'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Mensageria com RabbitMQ e SQS

O `catalogo-api` já tem Postgres, camadas e configuração tipada. Agora a
importação de produtos precisa sair do ciclo da requisição HTTP: `POST
/importacoes` registra o pedido, publica um comando em uma fila e responde
rápido; um worker consome a mensagem, faz upsert no Postgres e confirma. Se o
worker cair no meio, a mensagem volta; se a mensagem for inválida, vai para a
DLQ.

Este módulo ensina o modelo de entrega, os dois brokers mais comuns
(RabbitMQ e SQS), idempotência e operação de consumidores.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="axum"
    alt="Ferris ao lado de um serviço HTTP que entrega mensagens para uma fila, separando a API do worker."
    caption="A API publica o comando; o worker processa fora do ciclo da requisição."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod16`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod16)

Os exemplos de `lets-rust-codigo` deste módulo são isolados e não alteram o
workspace do Módulo 10; a evolução do `catalogo-api` é feita no seu projeto
seguindo a seção **Aplicando no `catalogo-api`** do laboratório. A implementação
integrada de referência está em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

O estado final enxuto dessa evolução, no domínio `catalogo`, está no
workspace acumulado
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api)
([evolução por módulo](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md)).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar entrega at-least-once, ack/nack, redelivery e DLQ com precisão;
- declarar topologia e consumir com `lapin` no RabbitMQ, incluindo publisher
  confirms, prefetch e dead-letter exchange;
- criar filas, DLQ, long polling e visibilidade com `aws-sdk-sqs` contra o
  Floci, incluindo FIFO e batching;
- tornar o consumidor idempotente com inbox no Postgres e propagar
  `correlation_id` para logs;
- coordenar shutdown gracioso entre `axum` e worker e testar com filas reais.

## Aulas

1. [Fundamentos e brokers](./1-fundamentos-brokers.md): fila como
   desacoplamento, garantias de entrega, DLQ, comandos e eventos, contrato
   `Mensagem` e RabbitMQ versus SQS.
2. [RabbitMQ com lapin](./2-rabbitmq-lapin.md): conexão, exchange e filas
   duráveis, publisher confirm, prefetch, ack manual e DLX.
3. [SQS com Floci](./3-sqs-floci.md): filas e DLQ, long polling,
   visibilidade, Redrive Policy, standard versus FIFO e batching.
4. [Idempotência e ordem](./4-idempotencia-correlacao-ordem.md): inbox no
   Postgres na mesma transação do efeito, correlation id, poison message e
   ordenação.
5. [Shutdown e operação](./5-shutdown-testes-operacao.md): `CancellationToken`,
   drenagem de mensagens em voo, testes com filas reais e checklist de
   operação.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas com
   SQS via Floci e Postgres.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O fluxo que atravessa o módulo é sempre o mesmo:

1. `POST /importacoes` valida o pedido e publica `Mensagem<ComandoImportacao>`
   na fila principal.
2. O worker recebe a mensagem, registra o `mensagem_id` na inbox
   (`mensagens_processadas`) e faz upsert em `produtos` na mesma transação.
3. Se o processamento der certo, confirma (ack) e a mensagem some da fila.
4. Se falhar de forma transitória, devolve a mensagem para redelivery; se for
   inválida ou estourar `maxReceiveCount`, ela vai para a DLQ.

## Infraestrutura local

O `compose.yaml` sobe três serviços: Postgres, RabbitMQ e Floci. O **Floci
emula serviços AWS (SQS e SNS em `:4566`)**; o **RabbitMQ não é emulado pelo
Floci** e sobe em um container próprio (`rabbitmq:4-management-alpine`) no
mesmo arquivo. As credenciais `test`/`test` são só para desenvolvimento local.

### Obtendo o Floci

O **Floci** é um emulador local de AWS, MIT, sem conta e sem token, que fala o
mesmo protocolo do SQS na porta `4566`. Há dois jeitos de rodar; escolha um:

**Opção 1: só Docker (não precisa instalar nada além do Docker).** É o modo
usado pelo `compose.yaml` abaixo. Para subir só o Floci:

```bash showLineNumbers
docker pull floci/floci:latest
docker run --name floci -d \
  -e AWS_ACCESS_KEY_ID=test \
  -e AWS_SECRET_ACCESS_KEY=test \
  -e AWS_DEFAULT_REGION=us-east-1 \
  -p 4566:4566 floci/floci:latest

export AWS_ENDPOINT_URL=http://localhost:4566
export AWS_ACCESS_KEY_ID=test
export AWS_SECRET_ACCESS_KEY=test
export AWS_DEFAULT_REGION=us-east-1
```

**Opção 2: CLI `floci` (opcional).** O binário baixa e gerencia o container
por você. Requer Docker ou Podman rodando.

```bash showLineNumbers
# macOS ou Linux: script de instalação
curl -fsSL https://floci.io/install.sh | sh

# macOS ou Linux: Homebrew
brew install floci-io/floci/floci

# Windows (PowerShell)
# iwr https://floci.io/install.ps1 | iex
```

Depois de instalar:

```bash showLineNumbers
floci start          # baixa a imagem e sobe o container na :4566
floci status         # estado do container e saúde do servidor
eval $(floci env)    # exporta endpoint, credenciais e região
floci logs --follow  # logs do container
floci stop           # encerra o emulador
```

`floci env` exporta `AWS_ENDPOINT_URL`, `AWS_ACCESS_KEY_ID`,
`AWS_SECRET_ACCESS_KEY` e `AWS_DEFAULT_REGION` (`us-east-1`). Com o Floci
rodando, `floci reset --yes` apaga todos os recursos sem parar o container, e
`floci doctor` diagnostica Docker, portas e ambiente. Os exemplos do módulo
usam `http://localhost:4566` explicitamente, então funcionam com as duas
opções; se algo não conectar, confira `docker ps` e a porta `4566`.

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
    healthcheck:
      test: ["CMD", "rabbitmq-diagnostics", "-q", "ping"]
      interval: 10s
      timeout: 5s
      retries: 10

  floci:
    image: floci/floci:latest
    environment:
      AWS_ACCESS_KEY_ID: test
      AWS_SECRET_ACCESS_KEY: test
      AWS_DEFAULT_REGION: us-east-1
    ports:
      - "4566:4566"

volumes:
  catalogo-pg:
```

Variáveis usadas pelos exemplos:

```bash showLineNumbers
export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
export AMQP_ADDR=amqp://catalogo:catalogo@localhost:5672/%2f
export AWS_ENDPOINT_URL=http://localhost:4566
export AWS_ACCESS_KEY_ID=test
export AWS_SECRET_ACCESS_KEY=test
export AWS_DEFAULT_REGION=us-east-1
```

## Dependências no `catalogo-api`

```toml showLineNumbers
[dependencies]
lapin = "4.13"
futures-lite = "2"
aws-config = "1.15"
aws-sdk-sqs = "1.127"
aws-credential-types = "1"
tokio-util = "0.7"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "migrate", "macros",
] }
tracing = "0.1"
```

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md), [04](../rust-module-4/index.md) e
[05](../rust-module-5/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md), onde o
workspace `catalogo` nasceu. Os exemplos deste módulo **não rodam no Rust
Playground**: precisam de Docker com os containers do compose.

## O que vem depois

O [Módulo 07: Segurança](../rust-module-7/index.md) está publicado e aplica
validação, segredos, autenticação com JWT, auditoria de dependências e logs
sem PII no `catalogo-api`. Depois vem o
[Módulo 08: Performance e profiling](../rust-module-8/index.md), com
`criterion`, profiling, `rayon` e release com LTO, e o
[projeto final opcional](../projeto-final.md). Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).
