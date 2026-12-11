---
sidebar_position: 5
sidebar_label: Observabilidade
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import RequestPipelineDiagram from '@site/src/components/RequestPipelineDiagram';

# Observabilidade

Uma API que só responde 200 não é observável. Quando algo falha em produção, você
precisa responder três perguntas: o que aconteceu (logs), onde o tempo foi gasto
(traces) e qual é a tendência (métricas). `tracing` e `tower-http` cobrem logs e
spans; `metrics` expõe números no formato Prometheus.

## Objetivo

Ao final desta aula, você será capaz de:

- configurar `tracing` com `EnvFilter` e logs JSON;
- criar spans por requisição e correlacionar com um request id;
- adicionar `TraceLayer` e as camadas de request id do `tower-http`;
- expor contadores e histogramas em `/metrics`;
- separar liveness de readiness;
- encerrar o servidor com graceful shutdown em `SIGTERM` e `Ctrl+C`.

## Os três sinais

| Sinal | Pergunta que responde | Ferramenta |
| --- | --- | --- |
| Log | o que aconteceu neste evento? | `tracing` |
| Trace | por onde a requisição passou e quanto demorou? | spans do `tracing` |
| Métrica | qual é a taxa, o erro e a latência ao longo do tempo? | `metrics` + Prometheus |

O request id amarra os três. Um log de erro sem request id é difícil de
correlacionar com a requisição que o gerou.

## `tracing` estruturado

<InteractiveCodeSnippet
    src="code/mod10/tracing-basico.rs"
    allowExecute={true}
    allowEdit={true} />

Um span representa um intervalo de trabalho. Eventos (`info!`, `warn!`,
`error!`) acontecem dentro de um span e herdam seus campos. O `#[instrument]`
cria um span com os argumentos da função; `fields(...)` adiciona campos
calculados.

No exemplo, `processar(42)` produz um span chamado `processar` com
`id=42` e `pedido=42`. Os eventos dentro dele aparecem aninhados.

## JSON e `EnvFilter`

<InteractiveCodeSnippet
    src="code/mod10/tracing-json.rs"
    allowExecute={false}
    allowEdit={false} />

Em produção, logs em JSON são fáceis de ingerir por Loki, Elasticsearch,
CloudWatch e afins. Em desenvolvimento, o formato legível com cores é melhor.

`EnvFilter` lê a variável `RUST_LOG`:

```bash showLineNumbers
RUST_LOG=info,tower_http=debug,catalogo_api=debug
```

Sem `EnvFilter`, `tracing_subscriber::fmt()` usa um nível padrão. As features
`env-filter` e `json` precisam estar no `Cargo.toml`; sem elas, os métodos
`with_env_filter` e `json` nem existem.

## Span por requisição e request id

<RequestPipelineDiagram
    variant="layers"
    caption="HTTP, domínio, banco e observabilidade: cada camada produz sinais diferentes."
/>

O `TraceLayer` cria um span por requisição. Para incluir o request id, use
`make_span_with` e as camadas de request id do `tower-http`. No `Cargo.toml`, o
`tower-http` precisa das features `trace` e `request-id`.

```rust showLineNumbers
use axum::{body::Body, http::{HeaderName, Request}};
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};

fn span_http(req: &Request<Body>) -> tracing::Span {
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or("-");

    tracing::info_span!(
        "http",
        method = %req.method(),
        path = %req.uri().path(),
        request_id = %request_id
    )
}

let app = Router::new()
    .layer(TraceLayer::new_for_http().make_span_with(span_http))
    .layer(SetRequestIdLayer::new(
        HeaderName::from_static("x-request-id"),
        MakeRequestUuid,
    ))
    .layer(PropagateRequestIdLayer::x_request_id());
```

O `SetRequestIdLayer` é externo ao `TraceLayer`, então gera o id antes do span.
O `PropagateRequestIdLayer` copia o id para a resposta. Se o cliente já enviou
`x-request-id`, ele é preservado; caso contrário, um UUID é gerado.

## Métricas Prometheus

O crate `metrics` é uma fachada. O `metrics-exporter-prometheus` instala o
recorder e mantém os dados em memória:

```rust showLineNumbers
use metrics_exporter_prometheus::PrometheusBuilder;

let handle = PrometheusBuilder::new().install_recorder()?;
```

No middleware, registre contadores e histogramas:

```rust showLineNumbers
use std::time::Instant;
use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;

async fn metricas(req: Request, next: Next) -> Response {
    let inicio = Instant::now();
    let metodo = req.method().as_str().to_owned();
    let rota = req
        .extensions()
        .get::<MatchedPath>()
        .map(|caminho| caminho.as_str().to_owned())
        .unwrap_or_else(|| "sem-rota".to_owned());

    let resposta = next.run(req).await;

    metrics::counter!(
        "http_requests_total",
        "method" => metodo,
        "route" => rota.clone(),
        "status" => resposta.status().as_u16().to_string()
    )
    .increment(1);
    metrics::histogram!("http_request_duration_seconds", "route" => rota)
        .record(inicio.elapsed().as_secs_f64());

    resposta
}
```

Use `MatchedPath` (`/itens/{id}`) e não o path bruto (`/itens/42`). O path bruto
cria uma série temporal por id e explode a cardinalidade do Prometheus.

A rota `/metrics` devolve `handle.render()`:

```rust showLineNumbers
async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    (
        [("content-type", "text/plain; version=0.0.4")],
        state.metrics.render(),
    )
}
```

## Health checks

<InteractiveCodeSnippet
    src="code/mod10/observabilidade.rs"
    allowExecute={false}
    allowEdit={false} />

Duas rotas com papéis diferentes:

- `GET /health/live` responde 200 se o processo está vivo. Não consulte o banco
  aqui: uma dependência lenta não deve reiniciar o processo.
- `GET /health/ready` responde 200 quando a API consegue atender. Consulte o
  banco com timeout e devolva 503 se ele falhar.

O orquestrador usa liveness para reiniciar e readiness para tirar a instância do
balanceador.

## Graceful shutdown

```rust showLineNumbers
axum::serve(listener, app)
    .with_graceful_shutdown(shutdown_signal())
    .await?;

pool.close().await;
```

`shutdown_signal` deve escutar `Ctrl+C` e `SIGTERM`. O `axum` para de aceitar
novas conexões, espera as requisições em andamento e só então devolve o controle.
Feche o pool depois disso para liberar as conexões do banco.

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| Esquecer o subscriber | nenhum log aparece | inicialize `tracing_subscriber` |
| `EnvFilter` inválido | panic ou erro de parse | valide a string de `RUST_LOG` |
| Instalar o recorder duas vezes | erro de recorder global | instale uma vez na `main` |
| Label com id ou path bruto | cardinalidade alta | use `MatchedPath` e rótulos fixos |
| `/health/ready` sempre 200 | tráfego vai para instância quebrada | cheque o banco |
| Logar token ou senha | vazamento de segredo | nunca inclua credenciais no log |
| Bloquear no handler | métrica de latência alta | use `spawn_blocking` |

## Resumo

- Logs dizem o que aconteceu; spans mostram o caminho; métricas mostram a
  tendência.
- `tracing` com `EnvFilter` e JSON é o padrão para produção.
- `TraceLayer` e request id correlacionam requisição, log e resposta.
- Métricas Prometheus usam contadores e histogramas com rótulos de baixa
  cardinalidade.
- Liveness não depende do banco; readiness depende.
- Graceful shutdown drena requisições e fecha o pool.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="5-observabilidade"
/>

Na última aula você empacota o serviço e publica a imagem:
[Docker e deploy](./6-docker-deploy.md).
