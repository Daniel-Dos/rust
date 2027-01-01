---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: observabilidade e caos no `armazem`

<div className="row">
<div className="col">

**Objetivo:** construir, em quatro etapas cumulativas, tracing com contexto
W3C, métricas/histogramas/SLO, logs correlacionados com auditoria e feature
flags, e a máquina de estados de operação com experimento de caos.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco diante de um painel com spans conectados, histogramas, linhas de log com trace_id, semáforos de health check e um botão de injeção de latência."
    caption="Quatro etapas cumulativas: cada uma compila sozinha, acumula os testes da anterior e é determinística."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Traces, spans, contexto W3C e amostragem](./1-tracing-spans-w3c-sampling.md);
- [Métricas, histogramas, cardinalidade e SLO](./2-metricas-histogramas-slo.md);
- [Logs correlacionados, auditoria e feature flags](./3-logs-correlacionados-auditoria-feature-flags.md);
- [Readiness, liveness, degradação e runbooks](./4-operacao-readiness-carga-runbooks.md);
- [Caos, carga, SLO e operação de incidentes](./5-caos-carga-slo-incidentes.md).

Parta do workspace `armazem` terminado no Módulo 09 e acrescente a crate
`armazem-obs`:

```bash showLineNumbers
cd static/code/mod28/projeto
cargo new --lib armazem/crates/armazem-obs
```

Registre o novo membro no `Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "armazem/crates/armazem-core",
    "armazem/crates/armazem-store",
    "armazem/crates/armazem-import",
    "armazem/crates/armazem-cli",
    "armazem/crates/armazem-runtime",
    "armazem/crates/armazem-wal",
    "armazem/crates/armazem-persist",
    "armazem/crates/armazem-ffi",
    "armazem/crates/armazem-mmap",
    "armazem/crates/armazem-proto",
    "armazem/crates/armazem-server",
    "armazem/crates/armazem-client",
    "armazem/crates/armazem-fast",
    "armazem/crates/armazem-dist",
    "armazem/crates/armazem-cluster",
    "armazem/crates/armazem-service",
    "armazem/crates/armazem-obs",
]
resolver = "3"
```

O `armazem-obs` não tem dependências externas e expõe cinco módulos: `trace`,
`metrics`, `logs`, `operacao` e `caos`. O pacote `aulas` passa a se chamar
`mod28-aulas` e traz um binário por exemplo do módulo
(`aula-tracing-w3c`, `aula-metricas-slo`, `aula-logs-auditoria`,
`aula-operacao-estado` e `aula-caos-carga`).

:::info[Código inicial e solução]
Os arquivos `...-inicial.rs` têm `TODO` e não passam nos testes até você
resolver. As soluções isoladas das etapas 1 a 4 ficam em
`static/code/mod28/lab/`; cada solução usa `#[path]` para reaproveitar a etapa
anterior, então os testes acumulam (5, 10, 15 e 22 testes ao final). O
workspace Cargo pronto está em
[`static/code/mod28/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod28`).
:::

Nada no laboratório usa `sleep`, sockets, crates de telemetria ou coletor
externo. Os formatos e algoritmos são os mesmos usados por OpenTelemetry,
Prometheus e logs JSON; a diferença é que aqui tudo roda em memória para ser
reproduzível.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-10" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Tracing W3C" default>

  **Objetivo:** implementar IDs de trace e span, contexto W3C `traceparent`,
  propagação de pai para filho, amostragem determinística e armazenamento de
  spans.

  **Tarefas:**

  1. Implemente `TraceId` (16 bytes), `SpanId` (8 bytes), conversão hex
     lowercase e rejeição de tudo zero.
  2. Implemente `TraceContext::novo`, `filho` (herda `trace_id` e `sampled`),
     `traceparent` (`00-trace-span-flags`) e `extrair` com validação de
     versão `00`, 4 partes, IDs e flags de 1 byte.
  3. Implemente `Amostrador` determinístico usando o primeiro `u64` do
     `trace_id` módulo o denominador; `0/10` nunca amostra e `10/10` sempre
     amostra.
  4. Implemente `Span` e `Tracer::registrar` guardando nome, contexto,
     duração, status e atributos em `BTreeMap`.
  5. Teste ida e volta de `traceparent`, entradas inválidas, herança de
     filho, amostrador determinístico e árvore de spans.

  :::tip[Dica]
  O `traceparent` é um contrato de interoperabilidade. Não aceite hex com
  maiúsculas, `trace_id` zero nem número errado de partes; é melhor iniciar
  um trace novo do que propagar um contexto inválido. O bit de amostragem
  viaja junto com o `trace_id`, então o filho nunca deve sortear de novo se o
  pai já decidiu.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-1-tracing-w3c-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-1-tracing-w3c-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod28/lab
  rustc --edition 2024 --test passo-1-tracing-w3c-solucao.rs -o /tmp/passo-1
  /tmp/passo-1
  ```

  Saída esperada (resumo):

  ```text
  running 5 tests
  test testes::amostrador_deterministico ... ok
  test testes::filho_herda_trace_e_decisao_de_amostragem ... ok
  test testes::spans_formam_arvore_com_atributos ... ok
  test testes::traceparent_ida_e_volta ... ok
  test testes::traceparent_invalido_e_recusado ... ok

  test result: ok. 5 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Métricas e SLO">

  **Objetivo:** implementar histogramas com baldes, métricas RED, avaliação
  de SLO com orçamento de erro e burn rate, proteção de cardinalidade e
  exposição no formato Prometheus.

  **Tarefas:**

  1. Reuse o passo 1 via `#[path]` para manter os testes anteriores.
  2. `Histograma` recebe limites ordenados e cria `baldes` com tamanho
     `limites.len() + 1`; `observar` atualiza soma, contagem e o balde
     correto; `quantil_aprox` devolve o limite do balde que contém o quantil.
  3. `abaixo_ou_igual(limite)` conta todas as observações cujo balde
     superior é `<= limite`, incluindo o balde `+Inf` quando o limite cobre
     o último bucket.
  4. `MetricasRed` mantém `requisicoes`, `erros` e histograma; `taxa_erro`
     divide erros por requisições.
  5. `Slo::avaliar(violacoes, total)` calcula `permitidos`, `burn_rate` e
     `cumprido`; `rotulo_seguro` bloqueia `trace_id`, `usuario_id`, `cpf` e
     `email`; `expor_prometheus` escreve `HELP`, `TYPE`, counter e histograma.
  6. Teste histograma, RED, SLO de disponibilidade, SLO de latência,
     exposição Prometheus e rótulos.

  :::tip[Dica]
  `quantil_aprox` é aproximado para cima: o p95 de 100 amostras com 92 abaixo
  de 100 ms e 8 acima cai no balde de 200 ms. Calibre os limites em torno do
  SLO que você quer medir; buckets muito largos escondem a diferença entre
  90 ms e 400 ms. E nunca use identidade de usuário como rótulo de métrica.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-2-metricas-histogramas-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-2-metricas-histogramas-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod28/lab
  rustc --edition 2024 --test passo-2-metricas-histogramas-solucao.rs -o /tmp/passo-2
  /tmp/passo-2
  ```

  Saída esperada: 10 testes passando (os 5 do passo 1 e os 5 do passo 2),
  incluindo `histograma_conta_baldes_e_quantil`,
  `red_calcula_taxa_e_p95`,
  `slo_disponibilidade_calcula_orcamento_e_burn_rate` e
  `prometheus_expoe_histograma_e_rotulos`.

  </TabItem>

  <TabItem value="passo-3" label="3 · Logs, auditoria e flags">

  **Objetivo:** emitir logs estruturados correlacionados com trace, redigir
  dados sensíveis, separar auditoria e implementar feature flags com rollout
  determinístico, override e kill switch.

  **Tarefas:**

  1. Reuse o passo 2 via `#[path]` para manter os testes anteriores.
  2. Defina `Nivel` ordenado (`Debug < Info < Warn < Error`) com texto e
     filtro no `Logger`.
  3. `Logger::log` descarta níveis abaixo do mínimo, sanitiza campos que
     contenham senha, token, cartão, CPF, segredo ou secret, e monta JSON com
     `ts`, `nivel`, `evento`, `trace_id`/`span_id` opcionais e `campos`
     ordenados.
  4. `Auditoria::registrar` grava linha separada com `ts`, `ator`, `acao`,
     `recurso` e `resultado`, sem filtro de nível.
  5. `FeatureFlags` usa hash FNV-1a com mistura (`bucket` em 0..100) sobre
     `nome:usuario`; a decisão testa kill switch, override e depois o
     percentual.
  6. Teste redação e correlação, filtro de nível, auditoria separada,
     rollout determinístico, override e kill switch.

  :::tip[Dica]
  Redija antes de gravar: se o valor sensível entrar no vetor de linhas, já
  vazou. O nome do evento deve ser um identificador estável, como
  `requisicao.recebida`, e não uma frase que muda a cada deploy. Para feature
  flag, use hash determinístico do usuário; com `rand()` a mesma pessoa veria
  a funcionalidade ligada em uma requisição e desligada na seguinte.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-3-logs-auditoria-flags-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-3-logs-auditoria-flags-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod28/lab
  rustc --edition 2024 --test passo-3-logs-auditoria-flags-solucao.rs -o /tmp/passo-3
  /tmp/passo-3
  ```

  Saída esperada: 15 testes passando (os 10 anteriores e os 5 novos),
  incluindo `log_redige_sensivel_e_correlaciona_trace`,
  `logger_respeita_nivel_minimo`,
  `auditoria_fica_separada_dos_logs` e
  `rollout_e_deterministico_e_respeita_percentual`.

  </TabItem>

  <TabItem value="passo-4" label="4 · Operação e caos">

  **Objetivo:** implementar a máquina de estados de saúde/degradação/carga e
  um experimento de caos determinístico com SLO e burn rate.

  **Tarefas:**

  1. Reuse o passo 3 via `#[path]` para manter os testes anteriores.
  2. Implemente `Servico` com `Estado` (`Iniciando`, `Pronto`, `Drenando`,
     `Encerrado`), `Modo` (`Normal`, `Degradado`, `SomenteLeitura`,
     `Indisponivel`), `Operacao` e `Motivo`.
  3. `readiness` exige estado `Pronto` e dependências obrigatórias
     saudáveis; `liveness` é falsa apenas em `Encerrado`; dependência
     opcional fora gera `Degradado`; dependência obrigatória fora gera
     `Indisponivel`.
  4. `aceitar` verifica estado, carga em voo (`Sobrecarga`), modo
     (`Indisponivel` ou `SomenteLeitura`) e devolve o motivo específico.
     `finalizar` só encerra com estado `Drenando` e `em_voo == 0`.
  5. `simular_caos` gera 200 requisições determinísticas com xorshift, aplica
     latência extra em percentual de requisições, erro percentual e fallback
     para leituras; calcula p95, disponibilidade, SLO, burn rate e ação.
  6. Teste ciclo de vida, dependência opcional, somente leitura, carga,
     caos de latência, fallback reduzindo erros e ação por burn rate.

  :::tip[Dica]
  Liveness não deve depender de banco ou cache: uma falha externa não pode
  causar reinício em cascata. Readiness pode cair enquanto o processo
  continua vivo, o que permite ao balanceador tirar o nó sem matar o
  processo. Na simulação de caos, use semente fixa e compare sempre com o
  baseline; mudar o serviço para agradar o teste esconde o problema em vez de
  revelá-lo.
  :::

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-4-operacao-caos-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod28/lab/passo-4-operacao-caos-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod28/lab
  rustc --edition 2024 --test passo-4-operacao-caos-solucao.rs -o /tmp/passo-4
  /tmp/passo-4
  ```

  Saída esperada: 22 testes passando (os 15 anteriores e os 7 novos),
  incluindo `servico_ciclo_de_vida`,
  `dependencia_opcional_degrada_sem_derrubar_readiness`,
  `caos_de_latencia_quebra_hipotese_de_latencia`,
  `fallback_reduz_erros_mas_nao_esconde_slo` e
  `burn_rate_define_acao_do_runbook`.

  </TabItem>
</Tabs>

## Integração no workspace

As etapas isoladas usam `rustc --test`; no workspace, o mesmo desenho vira os
módulos do `armazem-obs` e a integração completa no `armazem-service`:

```text
armazem/crates/armazem-obs/src/
├── trace.rs      # TraceId, SpanId, TraceContext, traceparent, Tracer
├── metrics.rs    # Histograma, MetricasRed, Slo, Prometheus
├── logs.rs       # Logger, Auditoria, FeatureFlags
├── operacao.rs   # Servico, Estado, Modo, Motivo
├── caos.rs       # CenarioCaos, simular_caos, acao_por_burn_rate
└── lib.rs        # reexporta a API pública

armazem/crates/armazem-service/src/
├── lib.rs        # Servico, Nucleo, observabilidade, saúde, flags e caos
└── cluster.rs    # ClusterRuntime, JournalRaft e ArmazemReplicado
```

Os exemplos das aulas ficam em `aulas/exemplos/` e podem ser executados pelo
Cargo:

```bash showLineNumbers
cd static/code/mod28/projeto
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p armazem-obs
cargo test -p armazem-service
cargo run -q -p mod28-aulas --bin aula-tracing-w3c
cargo run -q -p mod28-aulas --bin aula-metricas-slo
cargo run -q -p mod28-aulas --bin aula-logs-auditoria
cargo run -q -p mod28-aulas --bin aula-operacao-estado
cargo run -q -p mod28-aulas --bin aula-caos-carga
```

A CLI e o servidor usam o mesmo `Servico`. A CLI exercita o serviço local com
observabilidade, operação e caos:

```bash showLineNumbers
printf 'inserir sku-1 abc\nprometheus\npronto\nflags\ncaos iniciar\nobter sku-1\ncaos parar\nencerrar\n' \
  | cargo run -q -p armazem-cli
```

O servidor v2 sobe com o perfil rápido do WAL e o cliente consulta saúde,
métricas, importação e caos pelo protocolo:

```bash showLineNumbers
cargo run -q -p armazem-server -- --endereco 127.0.0.1:7878 --perfil rapido
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 health
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 metrics
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 import sku-2 def
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-iniciar
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-parar
```

O `armazem-obs` continua sendo uma biblioteca de contratos didáticos, mas
agora está ligado ao serviço: `Nucleo` registra métricas RED, spans, logs
correlacionados e saúde em cada operação; o protocolo v2 expõe `HEALTH`,
`READY`, `METRICS`, `IMPORT`, `CAOS_INICIAR` e `CAOS_PARAR`; e
`armazem-persist` usa `armazem-fast` no perfil rápido. Exportadores reais de
OpenTelemetry e Prometheus podem ser plugados na borda sem mudar o domínio.

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="6-laboratorio"
/>
