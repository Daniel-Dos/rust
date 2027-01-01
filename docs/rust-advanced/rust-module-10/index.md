---
sidebar_position: 0
sidebar_label: Observabilidade e caos
pagination_label: 'Trilha avançada: Módulo 10'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Observabilidade, operação e caos

O `armazem` agora é replicado, durável e capaz de se recuperar de partições.
Mas um sistema distribuído sem observabilidade é uma caixa-preta: quando a
latência sobe, quando uma escrita falha ou quando um nó novo recebe tráfego,
você precisa de **dados correlacionados** para descobrir o que aconteceu e de
um **runbook** para agir sem improviso.

Este módulo fecha a trilha avançada com tracing distribuído no padrão W3C,
métricas e histogramas, SLO e orçamento de erro, logs correlacionados,
auditoria, feature flags, health checks, degradação, teste de carga e
experimentos de caos. Tudo em código determinístico no crate `armazem-obs`
para você testar os conceitos sem depender de um coletor externo.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco diante de um painel com traces, gráficos de métricas, logs correlacionados, semáforos de prontidão e um experimento de caos controlado."
    caption="Observabilidade é a soma de sinais correlacionados com um contrato de operação: SLO, runbook e postmortem."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod28`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28). O workspace Cargo completo do laboratório fica em [`static/code/mod28/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28/projeto) e também no repositório [`lets-rust-codigo/avancado/mod28`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod28).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar os três pilares da observabilidade (logs, métricas e traces) e
  correlacioná-los por `trace_id` e `span_id`;
- gerar, validar e propagar contexto W3C `traceparent` e decidir amostragem
  de forma consistente;
- instrumentar serviços com contadores, histogramas, RED e USE, medir
  cardinalidade e exportar métricas no formato Prometheus;
- definir SLI, SLO, orçamento de erro e burn rate, e usar esses números para
  priorizar alertas e ações;
- escrever logs estruturados com redação de dados sensíveis, auditoria
  separada e feature flags com rollout determinístico;
- modelar liveness, readiness, degradação, sobrecarga e drain;
- conduzir um experimento de caos com hipótese de estado estável, medir o
  efeito com SLO e registrar o aprendizado em postmortem.

## Aulas

1. [Traces, spans, contexto W3C e sampling](./1-tracing-spans-w3c-sampling.md):
   trace, span, `traceparent`, propagação e amostragem.
2. [Métricas, histogramas, cardinalidade e SLO](./2-metricas-histogramas-slo.md):
   tipos de métrica, RED, USE, cardinalidade, SLI/SLO, burn rate e Prometheus.
3. [Logs correlacionados, auditoria e feature flags](./3-logs-correlacionados-auditoria-feature-flags.md):
   logs estruturados, redação, auditoria e rollout de flags.
4. [Readiness, liveness, degradação e runbooks](./4-operacao-readiness-carga-runbooks.md):
   ciclo de vida do serviço, modos de degradação, carga, drain e runbook.
5. [Caos, carga, SLO e operação de incidentes](./5-caos-carga-slo-incidentes.md):
   experimento de caos, tipos de teste de carga, burn rate, incidente e
   postmortem.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas:
   tracing, métricas, logs/flags e operação/caos.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 09 com `armazem-cluster` e `armazem-service` em
modo cluster real. No Módulo 10 ele ganha a crate **`armazem-obs`** e a
integração que liga os sinais ao serviço, à CLI, ao servidor v2, ao perfil
rápido do WAL e ao caos:

- **`trace`**: `TraceId`, `SpanId`, `TraceContext`, `traceparent`, `Span`,
  `Tracer` e `Amostrador`.
- **`metrics`**: `Histograma`, `MetricasRed`, `Slo`, exposição Prometheus e
  proteção de rótulos de alta cardinalidade.
- **`logs`**: `Logger` estruturado com redação e correlação, `Auditoria` e
  `FeatureFlags` com rollout determinístico.
- **`operacao`**: `Servico` com liveness, readiness, modo de degradação,
  carga e encerramento gracioso.
- **`caos`**: `CenarioCaos`, simulação determinística de latência e erros,
  SLO e ação recomendada por burn rate.
- **`armazem-service`**: decorator `Nucleo` que aplica `armazem-obs` nas
  operações reais, protocolo v2 administrativo e propagação de `traceparent`,
  perfil rápido do WAL e caos no serviço em execução.

```mermaid
flowchart LR
    accTitle: Sinais de observabilidade no armazem
    accDescr: Uma requisicao gera um trace com spans e um traceparent propagado. O servico atualiza metricas RED e histogramas de duracao, grava logs estruturados com trace_id e span_id e registra auditoria de acoes sensiveis. Health checks expoem readiness e liveness. Um experimento de caos injeta latencia ou erro e compara o resultado com o SLO.
    REQ["Requisicao<br/>protocolo v2"] --> SERVICE["armazem-service<br/>Nucleo"]
    SERVICE --> TRACE["Trace + spans<br/>W3C traceparent"]
    SERVICE --> METRICS["Metricas RED<br/>e histogramas"]
    SERVICE --> LOGS["Logs estruturados<br/>com trace_id e span_id"]
    TRACE --> CORR["Correlacao"]
    LOGS --> CORR
    METRICS --> SLO["SLI, SLO<br/>e burn rate"]
    SLO --> ALERTA["Alerta e runbook"]
    CAOS["Experimento de caos"] --> SERVICE
    SERVICE --> OPERACAO["Readiness, degradacao<br/>e fallback"]
    OPERACAO --> ALERTA
```

A regra que atravessa o módulo: **instrumentação não é enfeite**. Cada sinal
existe para responder a uma pergunta operacional concreta, e cada alerta deve
levar a uma ação ensaiada no runbook.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas
cumulativas: tracing W3C, métricas/histogramas/SLO, logs/auditoria/flags e
operação/caos. As soluções isoladas ficam em `static/code/mod28/lab/` e o
workspace completo em
[`static/code/mod28/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28/projeto).

## Fontes usadas

As aulas conferiram conceitos, formatos e boas práticas em:

- [OpenTelemetry: conceitos e sinais](https://opentelemetry.io/docs/concepts/signals/)
  e [especificação de traces](https://opentelemetry.io/docs/concepts/signals/traces/):
  traces, spans, atributos e correlação;
- [W3C Trace Context](https://www.w3.org/TR/trace-context/): formato
  `traceparent`, `tracestate` e propagação entre serviços;
- [Prometheus: tipos de métrica](https://prometheus.io/docs/concepts/metric_types/)
  e [histogramas e quantis](https://prometheus.io/docs/practices/histograms/):
  contadores, histogramas, rótulos e exposição;
- [Google SRE Book: Service Level Objectives](https://sre.google/sre-book/service-level-objectives/)
  e [Postmortem Culture](https://sre.google/sre-book/postmortem-culture/):
  SLI, SLO, orçamento de erro, burn rate e aprendizado sem culpa;
- [The USE Method](https://www.brendangregg.com/usemethod.html): utilização,
  saturação e erros de recursos;
- [Principles of Chaos Engineering](https://principlesofchaos.org/):
  hipótese de estado estável, raio de explosão e experimentos controlados;
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) e
  documentação de `std`: edition 2024 e APIs usadas nos exemplos.
