---
sidebar_position: 2
sidebar_label: 2. Métricas, histogramas e SLO
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Métricas, histogramas, cardinalidade e SLO

## Objetivo

- escolher entre contador, gauge e histograma para cada pergunta operacional;
- entender buckets, aproximação de quantis e o custo de um histograma;
- evitar explosão de cardinalidade por rótulos ruins;
- aplicar as métricas RED e USE em serviços e recursos;
- definir SLI, SLO, orçamento de erro e burn rate, e exportar métricas no
  formato Prometheus.

## Tipos de métrica

<LessonFigure
    name="lab"
    alt="Ferris diante de um painel com três gráficos: um contador crescendo, um gauge oscilando e um histograma em degraus com linhas de quantil."
    caption="Métrica boa é a que tem um tipo certo, rótulos limitados e uma pergunta operacional clara."
    size="small"
    align="right"
/>

Métricas são agregadas ao longo do tempo. Diferente de um log, você não
pergunta o que aconteceu com o pedido 42; você pergunta quantos pedidos
falharam nos últimos cinco minutos ou qual é o p95 de latência. O tipo da
métrica precisa combinar com a operação que você quer observar:

| Tipo | O que é | Como evolui | Exemplo no `armazem` |
| --- | --- | --- | --- |
| contador | valor monotonicamente crescente | só soma incrementos | `http_requisicoes_total`, `http_erros_total` |
| gauge | valor instantâneo que sobe e desce | substituído a cada leitura | conexões abertas, itens na fila, memória em bytes |
| histograma | contagem de observações em faixas e soma | acumula amostras em buckets | duração de requisições em milissegundos |
| summary | quantis calculados no cliente | agrega quantis por processo | útil isolado, ruim para agregar entre nós |

Um contador nunca deve diminuir (se precisar diminuir, provavelmente é gauge
ou falta um rótulo de reinício). Um histograma não guarda cada duração; ele
guarda quantas amostras caíram em cada limite de bucket, a soma e o total.
Isso permite calcular p95 aproximado por serviço, mas exige escolher bem os
limites: um bucket de 100 ms e o próximo de 10 s perdem a resolução entre
eles.

## Histogramas e quantis aproximados

No exemplo do laboratório, o histograma de duração usa limites
`25, 50, 100, 200` ms e mais um balde `+Inf`. Para responder "qual é o p95?",
o código acumula os baldes até atingir pelo menos 95% das amostras e devolve
o limite superior daquele balde. O resultado é uma aproximação para cima, não
o valor exato; por isso os limites devem refletir o que importa para o SLO.

```rust showLineNumbers
let mut hist = Histograma::novo(vec![25, 50, 100, 200]);
hist.observar(35);
hist.observar(120);
let p95 = hist.quantil_aprox(0.95);
let abaixo_100 = hist.abaixo_ou_igual(100);
```

Histogramas também produzem métricas no formato Prometheus:

```text
# HELP http_duracao_ms Duracao das requisicoes em ms
# TYPE http_duracao_ms histogram
http_duracao_ms_bucket{le="25"} 44
http_duracao_ms_bucket{le="50"} 92
http_duracao_ms_bucket{le="100"} 92
http_duracao_ms_bucket{le="200"} 100
http_duracao_ms_bucket{le="+Inf"} 100
http_duracao_ms_sum 3534
http_duracao_ms_count 100
```

O sufixo `_bucket` tem o rótulo `le` ("less than or equal"), e o balde
`+Inf` sempre tem a contagem total. `sum` e `count` permitem calcular média e
alimentar funções de quantil no Prometheus.

## Cardinalidade: o custo escondido dos rótulos

Cada combinação distinta de rótulos cria uma nova série temporal. Um contador
com `rota` e `status` pode ter dezenas de séries, o que é saudável. Colocar
`trace_id`, `usuario_id`, `cpf` ou `email` como rótulo cria uma série por
pedido ou por pessoa: milhões de séries em poucos minutos, memória e disco
esgotados no coletor. Cardinalidade é o principal motivo pelo qual um sistema
de métricas fica caro.

| Rótulo | Cardinalidade esperada | Pode usar em métrica? |
| --- | --- | --- |
| `metodo`, `rota`, `status` | baixa a média e controlada | sim, com valores normalizados |
| `regiao`, `shard`, `versao` | baixa | sim |
| `trace_id`, `span_id` | uma por requisição | não; use log/trace |
| `usuario_id`, `cpf`, `email` | uma por pessoa | não; use log/trace com redação |
| `chave` de negócio | cresce com o banco | não; agregue por prefixo ou categoria |

Uma regra prática é `rotulo_seguro(chave)`: listas de bloqueio para campos de
identidade e um teste que falha se alguém adicionar um rótulo proibido em uma
métrica. No laboratório, `trace_id` e `usuario_id` são explicitamente
recusados.

## RED, USE e SLO

Duas metodologias ajudam a escolher o que medir antes de criar painéis:

| Método | Foco | Componentes | Onde se aplica |
| --- | --- | --- | --- |
| RED | serviços e endpoints | Rate (taxa de requisições), Errors (taxa de erros), Duration (latência) | API HTTP, RPC, handler de fila |
| USE | recursos finitos | Utilization (ocupação), Saturation (fila/saturação), Errors (erros do recurso) | CPU, disco, conexões, pool de banco |

RED responde "o cliente está sendo bem atendido?". USE responde "o recurso
está aguentando?". Um pico de latência pode aparecer no RED sem que a CPU
esteja saturada, ou o USE pode mostrar disco saturado mesmo com poucas
requisições. Instrumente os dois quando o serviço tem ambos os tipos de
risco.

SLO traduz a expectativa do usuário em número. Três definições bastam:

- **SLI** (Service Level Indicator): a medida observada, como
  `requisicoes_sem_erro / total` em uma janela.
- **SLO** (Service Level Objective): o alvo interno, como 99% de
  disponibilidade ou 95% das requisições abaixo de 100 ms em 30 dias.
- **Orçamento de erro**: a fração que pode falhar sem violar o SLO. Para 99%
  em 100 requisições, o orçamento é 1 erro.
- **Burn rate**: quantas vezes o orçamento está sendo consumido por unidade
  de tempo. Burn rate 1 significa gastar o orçamento exatamente no ritmo da
  janela; burn rate 4 significa esgotar quatro vezes mais rápido.

No exemplo, 4 erros em 100 requisições contra um SLO de 99% dão burn rate 4 e
o SLO não é cumprido. A latência também tem um orçamento: 8 requisições acima
de 100 ms entre 100 contra um alvo de 95% dão 1,6 de burn rate. Alertas bons
costumam usar burn rate em janelas curtas e longas (por exemplo, 14,4 para
incidente rápido e 6 para alerta), não apenas "erro > 0".

```mermaid
flowchart LR
    accTitle: Do sinal ao alerta por SLO
    accDescr: Requisicoes alimentam contadores e histogramas. As metricas RED geram SLI de disponibilidade e latencia. O SLO compara o SLI com o objetivo e calcula o orcamento de erro e o burn rate. O burn rate decide se o alerta e normal, observacao, alerta ou incidente com runbook.
    REQ["Requisicoes"] --> RED["Metricas RED<br/>rate, errors, duration"]
    RED --> SLI["SLI<br/>disponibilidade e latencia"]
    SLI --> SLO["SLO + orcamento de erro"]
    SLO --> BURN["Burn rate"]
    BURN --> ACAO["Normal / Observar /<br/>Alerta / Incidente"]
```

## Exemplo executável

O exemplo registra 100 requisições determinísticas com 4 erros, calcula
p50/p95 aproximados, avalia dois SLOs, testa cardinalidade de rótulos e imprime
a exposição Prometheus do contador e do histograma:

<InteractiveCodeSnippet
    src="code/mod28/metricas_slo.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
RED: requisicoes=100 erros=4 taxa_erro=4.0% p95_ms=200 p50_ms=50
SLO disponibilidade: erro_permitido=1.0 erros=4 burn_rate=4.00 cumprido=false
SLO latencia_95_abaixo_100ms: abaixo_de_100=92 erros_de_latencia=8 burn_rate=1.60 cumprido=false
cardinalidade: series_seguras=4 trace_id_seguro=false usuario_id_seguro=false
# HELP http_requisicoes_total Total de requisicoes
# TYPE http_requisicoes_total counter
http_requisicoes_total 100
# HELP http_erros_total Total de erros
# TYPE http_erros_total counter
http_erros_total 4
# HELP http_duracao_ms Duracao das requisicoes em ms
# TYPE http_duracao_ms histogram
http_duracao_ms_bucket{le="25"} 44
http_duracao_ms_bucket{le="50"} 92
http_duracao_ms_bucket{le="100"} 92
http_duracao_ms_bucket{le="200"} 100
http_duracao_ms_bucket{le="+Inf"} 100
http_duracao_ms_sum 3534
http_duracao_ms_count 100
```

O que observar:

- **RED:** 100 requisições e 4 erros dão taxa de 4,0%. As durações foram
  geradas entre 10 e 49 ms para 92 requisições e entre 120 e 127 ms para 8,
  então o p50 cai no bucket de 50 ms e o p95 no bucket de 200 ms.
- **SLO de disponibilidade:** 99% de 100 permite 1 erro; observar 4 dá burn
  rate 4 e `cumprido=false`. O orçamento estourou quatro vezes mais rápido.
- **SLO de latência:** 92 de 100 ficaram abaixo de 100 ms; o alvo de 95% não
  foi atingido, com 8 violações contra orçamento de 5.
- **Cardinalidade:** quatro combinações `rota` x `status` são seguras;
  `trace_id` e `usuario_id` são recusados como rótulo. Em produção, um
  sistema de métricas deve rejeitar ou limitar esses rótulos o quanto antes.
- **Exposição Prometheus:** o texto inclui `HELP`, `TYPE`, os buckets
  cumulativos, `sum` e `count`. É esse formato que um agente de scrape lê.

## Integração no `armazem-service`

As métricas RED deixam de ser um exemplo isolado: o decorator `Nucleo` mede
cada operação da porta `Armazem` e registra erros, histograma e SLO. O
serviço expõe o texto Prometheus pela CLI (`prometheus`) e pelo protocolo v2
por `METRICS`.

```rust showLineNumbers
servico.inserir_ctx(&contexto, chave, valor)?;
let red = servico.metricas_red();
assert_eq!(red.requisicoes, 1);
let prometheus = servico.metricas_prometheus();
assert!(prometheus.contains("http_requisicoes_total"));
```

O `Slo` do serviço avalia o mesmo contador de erros e requisições e alimenta
o cálculo de burn rate usado no caos. O teste de observabilidade registra
duas operações, confirma `http_requisicoes_total 2`, spans e logs
correlacionados.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar gauge como contador de total | valor volta e a taxa fica sem sentido | usar contador monotônico para totais |
| escolher buckets distantes do SLO | quantil aproximado não distingue 90 ms de 400 ms | calibrar limites em torno do alvo de latência |
| colocar `trace_id` ou `usuario_id` em rótulo | milhões de séries e custo alto | usar log/trace para alta cardinalidade e bloquear o rótulo |
| analisar média de latência ignorando cauda | pico ruim escondido por requisições rápidas | usar histograma e quantis, olhando p95/p99 |
| definir SLO sem janela | número sem contexto de tempo | declarar janela, SLI, objetivo e orçamento |
| alertar por qualquer erro | excesso de alertas e fadiga | alertar por burn rate em janelas definidas |
| esquecer `+Inf` no histograma | contagem total não fecha | sempre incluir o último balde `+Inf` |

## Resumo

- Contador serve para totais, gauge para valor instantâneo e histograma para
  distribuição e quantis aproximados.
- Rótulos criam séries; cardinalidade precisa ser controlada e campos de
  identidade não devem virar métrica.
- RED mede serviço (taxa, erros, duração); USE mede recurso (utilização,
  saturação, erros).
- SLI é a medida, SLO é o alvo, orçamento de erro é a margem e burn rate é a
  velocidade de consumo; alerta por burn rate é mais acionável que alerta por
  valor instantâneo.

Métricas dizem o que está acontecendo em agregado, mas não contam a história
de um caso específico. A próxima aula conecta logs, auditoria e feature flags
aos traces: [Logs correlacionados, auditoria e feature flags](./3-logs-correlacionados-auditoria-feature-flags.md).

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="2-metricas-histogramas-slo"
/>
