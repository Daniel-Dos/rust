---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import RequestPipelineDiagram from '@site/src/components/RequestPipelineDiagram';

# Laboratório: `catalogo-api`

**Objetivo:** construir um workspace com domínio separado da API, CRUD HTTP,
validação, SQLite com migrations, observabilidade e imagem Docker.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar a integração completa.
:::

## Preparação

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Você vai criar o workspace `catalogo` do zero. O banco padrão é SQLite, então
não precisa de Docker para os passos 1 a 5. O passo 6 usa Docker.

Os exemplos abaixo são **estáticos**: envolvem vários arquivos, Cargo e banco.
Rode no seu projeto local, não no Playground.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a construção de uma API Rust com axum, sqlx, tracing e Docker."
    caption="Do domínio ao container, um passo por vez."
    size="small"
/>

</div>
</div>

## Por que dois crates?

O workspace separa o domínio da parte HTTP. `catalogo-core` é uma biblioteca
(`lib.rs`); `catalogo-api` é o binário (`main.rs`).

| Crate | Papel | Depende de |
| --- | --- | --- |
| `catalogo-core` | `Item`, `NovoItem`, `ErroValidacao` e as regras de validação | `serde`, `thiserror` |
| `catalogo-api` | rotas, `AppState`, `Repo`, banco, logs e o `main` | `axum`, `sqlx`, `tracing` e `catalogo-core` |

A dependência é em uma direção só: a API usa o core; o core não conhece a API.
O core não sabe o que é `axum`, `sqlx`, `StatusCode`, `Json` nem `AppState`.
Ele responde apenas "os dados são válidos?" e "qual é o formato do item?". Quem
traduz isso para HTTP e banco é a API. É por isso que o critério de aceite exige
que o core não dependa de `axum`, `sqlx` nem `tokio`.

O caminho de um `POST /itens` mostra a divisão:

1. o `axum` desserializa o corpo em `NovoItem`, um tipo do core;
2. o handler chama `novo.validar()`, uma regra do core;
3. o `Repo` da API grava e devolve um `Item`, outro tipo do core;
4. o handler converte o `Item` em JSON.

`[workspace.dependencies]` declara as versões uma vez. Cada crate "assina" só o
que usa com `.workspace = true`: o core assina `serde` e `thiserror`; a API
assina `axum`, `sqlx`, `tokio` e companhia, além de declarar
`catalogo-core = { path = "../catalogo-core" }`.

## Estrutura final

```text showLineNumbers
catalogo/
├── .github/
│   └── workflows/
│       └── ci.yml
├── crates/
│   ├── catalogo-core/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   └── catalogo-api/
│       ├── migrations/
│       │   └── <timestamp>_criar_itens.sql
│       ├── src/
│       │   ├── db.rs
│       │   ├── error.rs
│       │   ├── main.rs
│       │   ├── repo.rs
│       │   ├── routes.rs
│       │   ├── state.rs
│       │   └── telemetry.rs
│       ├── Cargo.toml
│       └── Dockerfile
├── .dockerignore
├── Cargo.toml
├── compose.yaml
└── Cargo.lock
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-10" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Workspace e handler" default>

  **Tarefas:**

  1. crie o workspace com `catalogo-core` e `catalogo-api`;
  2. compartilhe as dependências no `[workspace.dependencies]`;
  3. implemente `Item`, `NovoItem` e `ErroValidacao` no core;
  4. exponha `GET /health/live` na API;
  5. suba com `cargo run -p catalogo-api` e confirme o 200.

  ```toml showLineNumbers
  # Cargo.toml
  [workspace]
  resolver = "3"
  members = ["crates/catalogo-core", "crates/catalogo-api"]

  [workspace.package]
  version = "0.1.0"
  edition = "2024"
  rust-version = "1.100"
  license = "MIT"

  [workspace.dependencies]
  anyhow = "1.0.105"
  axum = "0.8.9"
  dotenvy = "0.15.7"
  metrics = "0.25.1"
  metrics-exporter-prometheus = "0.19.0"
  serde = { version = "1.0.230", features = ["derive"] }
  sqlx = { version = "0.9.1", default-features = false, features = ["runtime-tokio", "sqlite", "macros"] }
  thiserror = "2.0.21"
  tokio = { version = "1.54.1", features = ["full"] }
  tower-http = { version = "0.7.1", features = ["trace", "request-id"] }
  tracing = "0.1.44"
  tracing-subscriber = { version = "0.3.23", features = ["env-filter", "json"] }
  ```

  ```toml showLineNumbers
  # crates/catalogo-core/Cargo.toml
  [package]
  name = "catalogo-core"
  version.workspace = true
  edition.workspace = true
  rust-version.workspace = true

  [dependencies]
  serde.workspace = true
  thiserror.workspace = true
  ```

  ```toml showLineNumbers
  # crates/catalogo-api/Cargo.toml
  [package]
  name = "catalogo-api"
  version.workspace = true
  edition.workspace = true
  rust-version.workspace = true
  license.workspace = true

  [dependencies]
  anyhow.workspace = true
  axum.workspace = true
  catalogo-core = { path = "../catalogo-core" }
  dotenvy.workspace = true
  metrics.workspace = true
  metrics-exporter-prometheus.workspace = true
  serde.workspace = true
  sqlx.workspace = true
  thiserror.workspace = true
  tokio.workspace = true
  tower-http.workspace = true
  tracing.workspace = true
  tracing-subscriber.workspace = true
  ```

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-core-lib.rs"
      allowExecute={false}
      allowEdit={false} />

  ```rust showLineNumbers
  // crates/catalogo-api/src/main.rs
  use axum::{Router, http::StatusCode, routing::get};

  #[tokio::main]
  async fn main() -> anyhow::Result<()> {
      let app = Router::new().route("/health/live", get(|| async { StatusCode::OK }));
      let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
      axum::serve(listener, app).await?;
      Ok(())
  }
  ```

  ```bash showLineNumbers
  cargo run -p catalogo-api
  curl -i http://127.0.0.1:8080/health/live
  ```

  **Critérios de aceite:**

  - `cargo check --workspace` passa;
  - o core não depende de `axum`, `sqlx` nem `tokio`;
  - `GET /health/live` responde 200;
  - o workspace usa `resolver = "3"` e edition 2024.

  </TabItem>
  <TabItem value="passo-2" label="2 · Router CRUD">

  **Tarefas:**

  1. crie um `Repo` em memória com `Arc<RwLock<HashMap<i64, Item>>>`;
  2. implemente `listar`, `buscar`, `criar`, `atualizar` e `remover`;
  3. exponha `GET/POST /itens` e `GET/PUT/DELETE /itens/{id}`;
  4. devolva 201 com `Location` na criação, 204 no delete e 404 quando faltar;
  5. teste com `curl` os cinco métodos.

  A [aula 2](./2-axum-http.md) já tem o CRUD em memória (`listar`, `buscar`,
  `criar`, `atualizar` e `remover`) sobre um `AppState`. Aqui a tarefa é
  reorganizar: crie um `Repo` com a mesma interface e mantenha os handlers
  finos, sem `HashMap` nem lock dentro deles.

  <RequestPipelineDiagram
      alt="A requisição passa pelo middleware, pelos extractors, pelo handler, pela camada opcional de service e pelo repositório antes de virar resposta HTTP."
      caption="Middleware, extractor, handler e repositório: no laboratório o Repo ocupa a última camada; a camada de service entre eles é opcional."
  />

  O handler não deveria montar SQL nem conhecer detalhes de HTTP. Ele lê a
  entrada, chama o `Repo` e converte o resultado em resposta. Essa separação é o
  que permite testar a regra de negócio sem subir um servidor.

  ```rust showLineNumbers
  let app = Router::new()
      .route("/itens", get(listar).post(criar))
      .route("/itens/{id}", get(buscar).put(atualizar).delete(remover))
      .with_state(state);
  ```

  ```bash showLineNumbers
  curl -i -X POST http://127.0.0.1:8080/itens \
    -H 'content-type: application/json' \
    -d '{"nome":"Caneta","precoCentavos":250}'
  curl -i http://127.0.0.1:8080/itens
  curl -i http://127.0.0.1:8080/itens/1
  curl -i -X PUT http://127.0.0.1:8080/itens/1 \
    -H 'content-type: application/json' \
    -d '{"nome":"Caneta azul","precoCentavos":300}'
  curl -i -X DELETE http://127.0.0.1:8080/itens/1
  ```

  **Dica:** o `Repo` em memória é temporário. No passo 4 ele é substituído pela
  implementação SQLite, mas os handlers e as rotas continuam iguais.

  **Critérios de aceite:**

  - o CRUD funciona nos cinco métodos;
  - o path usa `{id}`, não `:id`;
  - id inexistente devolve 404;
  - a criação devolve 201 e `Location`;
  - o delete devolve 204 sem corpo.

  </TabItem>
  <TabItem value="passo-3" label="3 · Validação e erros">

  **Tarefas:**

  1. valide `nome` e `precoCentavos` no core;
  2. implemente `ApiError` com `IntoResponse`;
  3. responda 422 para validação e 400 para JSON malformado;
  4. use `application/problem+json`;
  5. logue o erro 500 sem expor detalhes ao cliente.

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-error.rs"
      allowExecute={false}
      allowEdit={false} />

  ```bash showLineNumbers
  curl -i -X POST http://127.0.0.1:8080/itens \
    -H 'content-type: application/json' \
    -d '{"nome":"  ","precoCentavos":0}'
  curl -i -X POST http://127.0.0.1:8080/itens \
    -H 'content-type: application/json' \
    -d '{oops'
  ```

  **Critérios de aceite:**

  - `nome` vazio, `nome` longo e preço inválido viram 422;
  - o detalhe da validação lista todos os erros;
  - JSON malformado vira 400;
  - `Content-Type` diferente de JSON vira 415;
  - erro 500 não contém SQL nem stack trace;
  - a resposta de erro usa `application/problem+json`.

  </TabItem>
  <TabItem value="passo-4" label="4 · SQLite e migrations">

  **Tarefas:**

  1. adicione `sqlx` com as features `runtime-tokio`, `sqlite` e `macros`;
  2. instale o `sqlx-cli` com a feature `sqlite` e crie a migration com
     `sqlx migrate add criar_itens`;
  3. preencha a migration criada e rode `sqlx migrate run` como passo separado,
     antes de subir a API;
  4. crie o pool a partir de `DATABASE_URL`;
  5. troque o repositório em memória por `query_as`, `FromRow` e `RETURNING`;
  6. repita o CRUD do passo 2;
  7. provoque uma violação de unicidade e confirme o 409.

  ```sql showLineNumbers
  -- crates/catalogo-api/migrations/<timestamp>_criar_itens.sql
  CREATE TABLE IF NOT EXISTS itens (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      nome TEXT NOT NULL UNIQUE,
      preco_centavos INTEGER NOT NULL CHECK (preco_centavos > 0)
  );
  ```

  ```rust showLineNumbers
  // crates/catalogo-api/src/state.rs
  use metrics_exporter_prometheus::PrometheusHandle;
  use sqlx::SqlitePool;

  use crate::repo::Repo;

  #[derive(Clone)]
  pub struct AppState {
      pub repo: Repo,
      pub pool: SqlitePool,
      pub metrics: PrometheusHandle,
  }
  ```

  ```rust showLineNumbers
  // trecho da main no passo 4
  let pool = db::conectar(&database_url).await?;
  // O schema já foi aplicado por `sqlx migrate run` antes de subir a API.
  let metrics = metrics_exporter_prometheus::PrometheusBuilder::new()
      .install_recorder()?;
  let state = AppState {
      repo: Repo::new(pool.clone()),
      pool: pool.clone(),
      metrics,
  };
  let app = routes::router(state);
  ```

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-db.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-repo.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-routes.rs"
      allowExecute={false}
      allowEdit={false} />

  ```bash showLineNumbers
  cargo install sqlx-cli --no-default-features --features sqlite
  export DATABASE_URL=sqlite://catalogo.db
  sqlx migrate add criar_itens --source crates/catalogo-api/migrations
  # preencha o arquivo criado e, em seguida:
  sqlx migrate run --source crates/catalogo-api/migrations
  sqlx migrate info --source crates/catalogo-api/migrations
  cargo run -p catalogo-api
  ```

  **Dica:** o `sqlx-cli` procura `migrations/` no diretório atual por padrão.
  Como o workspace fica na raiz e a pasta está no crate `catalogo-api`, passe
  `--source crates/catalogo-api/migrations` ou rode o CLI de dentro da pasta da
  API com o mesmo `DATABASE_URL`. Mantenha a criação e a aplicação das
  migrations como passo separado, antes de subir a API.

  **Critérios de aceite:**

  - o pool é criado uma vez na `main`;
  - o banco é criado se não existir;
  - a migration é aplicada por `sqlx migrate run` antes de subir a API;
  - `listar` e `buscar` usam `query_as` com `FromRow`;
  - `criar` e `atualizar` usam `RETURNING`;
  - nome duplicado devolve 409;
  - id inexistente devolve 404;
  - nenhuma query interpola entrada do usuário.

  </TabItem>
  <TabItem value="passo-5" label="5 · Observabilidade">

  **Tarefas:**

  1. configure `tracing` com JSON em produção e texto em desenvolvimento;
  2. adicione `TraceLayer` e request id;
  3. registre `http_requests_total` e `http_request_duration_seconds`;
  4. exponha `/metrics`;
  5. separe `/health/live` de `/health/ready`;
  6. trate `Ctrl+C` e `SIGTERM` com graceful shutdown.

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-state.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-telemetry.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod10/lab/catalogo-api-main.rs"
      allowExecute={false}
      allowEdit={false} />

  ```bash showLineNumbers
  APP_ENV=production RUST_LOG=info,tower_http=debug cargo run -p catalogo-api
  curl -s http://127.0.0.1:8080/metrics | head
  curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8080/health/ready
  ```

  **Critérios de aceite:**

  - logs de produção são JSON;
  - cada requisição tem `request_id` no span;
  - `/metrics` expõe contador e histograma;
  - `/health/live` não consulta o banco;
  - `/health/ready` devolve 503 quando o banco falha;
  - `SIGTERM` encerra sem cortar requisição em andamento;
  - o pool é fechado no fim.

  </TabItem>
  <TabItem value="passo-6" label="6 · Docker e compose">

  **Tarefas:**

  1. crie o `Dockerfile` multi-stage na pasta da API;
  2. use `rust:1.100-slim-bookworm` no build e `debian:bookworm-slim` no
     runtime;
  3. rode como usuário `app`, sem root;
  4. adicione `.dockerignore`;
  5. suba com `docker compose up --build`;
  6. confira o healthcheck e o volume do SQLite;
  7. opcionalmente, suba o Postgres com `--profile postgres`.

  O `Dockerfile` completo está na [aula 6](./6-docker-deploy.md). O ponto
  crítico é copiar as fontes reais, dar `touch` nos arquivos e rodar o segundo
  build no mesmo `RUN` do cache:

  ```dockerfile showLineNumbers
  COPY crates ./crates

  RUN --mount=type=cache,target=/usr/local/cargo/registry \
      --mount=type=cache,target=/app/target \
      touch crates/catalogo-core/src/lib.rs crates/catalogo-api/src/main.rs \
      && cargo build --release --locked -p catalogo-api \
      && cp target/release/catalogo-api /app/catalogo-api
  ```

  ```yaml showLineNumbers
  services:
    api:
      build:
        context: .
        dockerfile: crates/catalogo-api/Dockerfile
      environment:
        APP_ENV: production
        DATABASE_URL: sqlite:///data/catalogo.db
        RUST_LOG: info,tower_http=debug
      ports:
        - "8080:8080"
      volumes:
        - catalogo-data:/data
      healthcheck:
        test: ["CMD", "curl", "-fsS", "http://127.0.0.1:8080/health/ready"]
        interval: 10s
        timeout: 3s
        retries: 5

  volumes:
    catalogo-data:
  ```

  ```bash showLineNumbers
  docker compose up --build
  docker compose ps
  docker compose logs -f api
  docker compose down
  ```

  **Critérios de aceite:**

  - `docker build` termina sem erro;
  - a imagem roda como `app`, não root;
  - `docker compose config` é válido;
  - o healthcheck fica `healthy`;
  - o dado sobrevive a `docker compose restart`;
  - a imagem não contém `.env`, `target` nem banco local.

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. adicione paginação com `limite` e `offset` na listagem;
  2. adicione filtro por nome com `WHERE nome LIKE ?`;
  3. implemente `PATCH` parcial com `Option<T>` e `skip_serializing_if`;
  4. adicione um teste de integração que sobe o router com `tower::ServiceExt`;
  5. adicione um endpoint `/itens/{id}/historico` com transação;
  6. habilite a feature `postgres`, troque o pool e rode a migration em
     Postgres;
  7. adicione rate limit com `tower_governor` ou `tower::limit`;
  8. exponha um painel Prometheus para `http_requests_total` e latência p95.

  **Critério extra:** o teste de integração não pode depender de porta fixa nem
  de ordem de execução.

  </TabItem>
</Tabs>

## Critérios de aceite gerais

- [ ] `cargo fmt --all -- --check` passa;
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passa;
- [ ] `cargo test --workspace` passa;
- [ ] o core não depende de HTTP nem de banco;
- [ ] todas as rotas devolvem status coerentes;
- [ ] validação e erros usam Problem Details;
- [ ] migrations são versionadas e idempotentes;
- [ ] logs, métricas e health checks funcionam;
- [ ] a imagem roda non-root e passa no healthcheck;
- [ ] nenhum segredo está no repositório ou na imagem.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
