# Módulo 28: Observabilidade, operação e caos

Códigos espelhados do site do curso: [Módulo 10 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-10/).

**Objetivo do módulo:** instrumentar o `armazem` com tracing, métricas, logs
correlacionados, feature flags, health checks, degradação, carga e
experimentos de caos, usando SLO e orçamento de erro para decidir quando agir.

O diretório parte do workspace do Módulo 09, que já tem o cluster real em
TCP e a camada `armazem-service`, e acrescenta `armazem-obs` e a integração
final:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod28-aulas`), com um
  binário para cada exemplo:
  - `aula-tracing-w3c`: trace, spans, `traceparent` W3C, propagação e
    amostragem;
  - `aula-metricas-slo`: histogramas, RED, cardinalidade, SLO e exposição
    Prometheus;
  - `aula-logs-auditoria`: logs estruturados com redação, auditoria e feature
    flags com rollout determinístico;
  - `aula-operacao-estado`: liveness, readiness, degradação, carga e drenagem;
  - `aula-caos-carga`: experimento de caos, latência, erros, fallback e burn
    rate.
- `armazem/crates/armazem-obs`: biblioteca didática sem dependências externas,
  com:
  - `trace`: `TraceId`, `SpanId`, `TraceContext`, `traceparent`, `Amostrador`,
    `Span` e `Tracer`;
  - `metrics`: `Histograma`, `MetricasRed`, `Slo`, exposição Prometheus e
    proteção de rótulos;
  - `logs`: `Logger` com redação e correlação, `Auditoria` e
    `FeatureFlags`;
  - `operacao`: `Servico` com estado, modo de degradação, carga e drain;
  - `caos`: `CenarioCaos`, `simular_caos`, SLO e `acao_por_burn_rate`.
- `armazem/crates/armazem-service`: camada de aplicação compartilhada por CLI
  e servidor. O decorator `Nucleo` aplica `armazem-obs` nas operações reais,
  o protocolo v2 expõe `HEALTH`, `READY`, `METRICS`, `IMPORT`,
  `CAOS_INICIAR` e `CAOS_PARAR`, e o perfil rápido do `persist` usa
  `armazem-fast` no replay e na verificação do WAL.
- `armazem/crates/armazem-cluster` + `ClusterRuntime`: consenso por nó com
  RPC TCP, diário WAL, snapshot, lease e fencing de `armazem-dist`.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas do laboratório, autossuficientes para rodar
  com `rustc --test` (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod28/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de
`Rust-curso-pt-br/static/code/mod28/lab/`.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod28`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `tracing_w3c.rs` | `aulas/exemplos/tracing_w3c.rs` | `aula-tracing-w3c` |
| `metricas_slo.rs` | `aulas/exemplos/metricas_slo.rs` | `aula-metricas-slo` |
| `logs_auditoria.rs` | `aulas/exemplos/logs_auditoria.rs` | `aula-logs-auditoria` |
| `operacao_estado.rs` | `aulas/exemplos/operacao_estado.rs` | `aula-operacao-estado` |
| `caos_carga.rs` | `aulas/exemplos/caos_carga.rs` | `aula-caos-carga` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `...-inicial.rs` com `TODO` e um `...-solucao.rs`
completo; a solução de cada etapa reaproveita a anterior via `#[path]`, então
os testes acumulam.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-tracing-w3c-solucao.rs` | tracing, spans, traceparent W3C e amostragem |
| 2 | `passo-2-metricas-histogramas-solucao.rs` | histogramas, RED, cardinalidade, SLO e Prometheus |
| 3 | `passo-3-logs-auditoria-flags-solucao.rs` | logs correlacionados, auditoria e feature flags |
| 4 | `passo-4-operacao-caos-solucao.rs` | operação, degradação, carga e experimento de caos |

## Comandos

```bash showLineNumbers
cd static/code/mod28/projeto
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p armazem-obs
cargo test -p armazem-service

# CLI com observabilidade, operação e caos
printf 'inserir sku-1 abc\nprometheus\npronto\nflags\ncaos iniciar\nobter sku-1\ncaos parar\nencerrar\n' \
  | cargo run -q -p armazem-cli

# servidor v2 com admin, trace e perfil rápido
cargo run -q -p armazem-server -- --endereco 127.0.0.1:7878 --perfil rapido
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 health
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 metrics
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 import sku-2 def
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-iniciar
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-parar

# exemplos das aulas
cargo run -q -p mod28-aulas --bin aula-tracing-w3c
cargo run -q -p mod28-aulas --bin aula-metricas-slo
cargo run -q -p mod28-aulas --bin aula-logs-auditoria
cargo run -q -p mod28-aulas --bin aula-operacao-estado
cargo run -q -p mod28-aulas --bin aula-caos-carga

# laboratório isolado com rustc
cd lab/intermediarios
rustc --edition 2024 --test passo-4-operacao-caos-solucao.rs -o /tmp/passo-4
/tmp/passo-4
```
