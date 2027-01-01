---
sidebar_position: 5
sidebar_label: 5. Caos, carga e incidentes
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Caos, carga, SLO e operação de incidentes

## Objetivo

- formular uma hipótese de estado estável e um experimento de caos com raio de
  explosão controlado;
- diferenciar tipos de teste de carga e escolher o que rodar em CI e o que
  rodar em ambiente dedicado;
- conectar métricas e SLO a ações de runbook por burn rate;
- conduzir incidente e postmortem sem culpa, com ações de prevenção.

## O que é um experimento de caos

<LessonFigure
    name="lab"
    alt="Ferris em um laboratório controla uma válvula que injeta latência em uma parte pequena do tráfego enquanto observa gráficos de p95, SLO e o estado do serviço."
    caption="Caos não é quebrar produção por acaso: é testar uma hipótese com escopo e reversão conhecidos."
    size="small"
    align="right"
/>

**Engenharia de caos** é a prática de experimentar com falhas reais de forma
controlada para descobrir fragilidades antes que elas apareçam em um
incidente. Um experimento útil tem cinco partes:

| Parte | O que é | Exemplo no `armazem` |
| --- | --- | --- |
| hipótese de estado estável | condição observável que deve permanecer verdadeira | p95 menor ou igual a 200 ms e disponibilidade maior ou igual a 99% no cenário |
| injeção de falha | perturbação específica e reversível | adicionar 180 ms em 20% das requisições |
| raio de explosão | parcela do tráfego e dos nós afetados | um nó de um cluster de três, somente ambiente de teste |
| observação | métricas, traces, logs e health checks usados para julgar | p95, taxa de erro, burn rate, readiness |
| reversão e aprendizado | como desligar a falha e o que registrar | desativar injeção, restaurar config, registrar achado |

Sem hipótese, o experimento vira susto. Sem raio de explosão controlado, vira
incidente. Sem reversão rápida, vira aposta. No Módulo 08 você aprendeu a
injetar partição e atraso em rede simulada; aqui a mesma ideia é aplicada com
métricas e SLO para dizer se o serviço cumpriu o contrato durante a falha.

A ordem recomendada é: medir baseline, definir hipótese, escolher uma falha
pequena, executar em ambiente isolado ou com percentual baixo, comparar
baseline com resultado, reverter e só então aumentar o alcance. Se a hipótese
falhar, você encontrou um bug ou uma suposição errada de arquitetura; registre
o achado e crie um teste automatizado.

## Tipos de teste de carga

Teste de carga não é só "mandar muito tráfego". Cada tipo responde a uma
pergunta diferente:

| Tipo | Objetivo | Como se parece | O que costuma revelar |
| --- | --- | --- | --- |
| smoke | confirmar que o caminho básico funciona | poucas requisições, curto | erro de deploy ou configuração |
| baseline | medir o comportamento normal | carga esperada de produção | p95 e throughput de referência |
| stress | encontrar o limite e o modo de falha | aumenta até degradar | saturação, fila, recusa, memória |
| soak | verificar vazamentos ao longo do tempo | carga moderada por horas | memória, descritores, compactação |
| spike | verificar picos súbitos | subida e descida rápida | autoescala, cold start, sobrecarga |

Testes de carga precisam de ambiente isolado, dados representativos e
critério de sucesso. Rodar carga em produção sem controle polui métricas e
pode virar incidente. Em CI, prefira testes determinísticos de lógica,
orçamento de latência e simulação; medições de throughput vão para ambiente
dedicado em release.

O experimento de caos também deve ser reproduzível. No exemplo executável,
cada cenário recebe uma semente fixa e gera 200 requisições com função
xorshift; latência, erros e fallback são calculados deterministicamente. Isso
permite comparar baseline, caos de latência, caos de erro sem fallback e caos
com fallback sem depender de máquina ou agendamento.

## Do SLO ao incidente: burn rate e postmortem

SLO não é só um número em um painel. Ele define quando o serviço está quebrando
a promessa com o usuário e qual é a prioridade da resposta:

- **burn rate baixo (menor ou igual a 1):** o consumo do orçamento está no ritmo planejado;
  nada a fazer além de acompanhar.
- **burn rate acima de 1:** o orçamento está sendo consumido mais rápido do
  que a janela; abrir investigação e observar a tendência.
- **burn rate alto (> 6):** alerta acionável; aplicar mitigação prevista no
  runbook, como fallback, redução de tráfego ou rollback de flag.
- **burn rate muito alto (> 14,4):** incidente; página o plantonista, abrir
  canal de comunicação e seguir o runbook de contenção.

```mermaid
flowchart TD
    accTitle: Fluxo de um experimento de caos ate o postmortem
    accDescr: O baseline e medido e uma hipotese de estado estavel e escrita. A falha e injetada com raio de explosao controlado. Metricas e SLO sao observados durante o experimento. Se a hipotese falha, a falha e revertida, o incidente e contido com runbook e um postmortem sem culpa gera acoes e testes de regressao.
    BASE["Baseline medido"] --> HIPO["Hipotese de estado estavel"]
    HIPO --> INJ["Injecao controlada<br/>latencia, erro, particao"]
    INJ --> OBS["Metricas + SLO + traces<br/>durante o experimento"]
    OBS --> OK{"Hipotese mantida?"}
    OK -->|"sim"| APRENDE["Registrar limite e<br/>aumentar confianca"]
    OK -->|"nao"| REVERTE["Reverter falha<br/>e conter impacto"]
    REVERTE --> RUNBOOK["Runbook e mitigacao"]
    RUNBOOK --> POST["Postmortem sem culpa<br/>acoes e teste de regressao"]
```

Quando o incidente acontece, o runbook guia a contenção e o **postmortem sem
culpa** transforma o evento em aprendizado. Um bom postmortem tem linha do
tempo, impacto medido em SLO, causa raiz (não "foi o fulano"), o que funcionou
bem e ações com dono e prazo. Ele não busca culpa: busca entender por que o
sistema permitiu que aquela falha causasse aquele impacto e qual mudança reduz
a chance de repetição.

```mermaid
flowchart LR
    accTitle: Burn rate orienta a resposta operacional
    accDescr: Um burn rate baixo indica normalidade. Acima de um o orcamento de erro acelera e pede observacao. Acima de seis vira alerta com mitigacao. Acima de 14,4 vira incidente com runbook e comunicacao.
    B0["burn <= 1<br/>normal"] --> B1["1 < burn <= 6<br/>observar"]
    B1 --> B2["6 < burn <= 14,4<br/>alerta e mitigar"]
    B2 --> B3["burn > 14,4<br/>incidente e runbook"]
```

## Exemplo executável

O exemplo compara quatro cenários determinísticos com 200 requisições:
baseline, caos de latência (180 ms extras em 20% das requisições), caos de
erro sem fallback e o mesmo caos com fallback para leituras:

<InteractiveCodeSnippet
    src="code/mod28/caos_carga.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
baseline: req=200 erros=0 p95_ms=59 disponibilidade=100.00% latencia_slo=true disp_slo=true burn_rate=0.00 acao="normal"
caos_latencia: req=200 erros=0 p95_ms=232 disponibilidade=100.00% latencia_slo=false disp_slo=true burn_rate=0.00 acao="normal"
caos_erros_sem_fallback: req=200 erros=18 p95_ms=59 disponibilidade=91.00% latencia_slo=true disp_slo=false burn_rate=9.00 acao="alerta: investigar e aplicar mitigacao"
caos_erros_com_fallback: req=200 erros=8 p95_ms=58 disponibilidade=96.00% latencia_slo=true disp_slo=false burn_rate=4.00 acao="observar: orcamento de erro sendo consumido"
hipotese_estavel: baseline=true caos_latencia=false caos_erros=false
reducao_erros_com_fallback: sem=18 com=8 diferenca=10
```

O que observar:

- **Baseline:** sem falha injetada, p95 fica em 59 ms, não há erros e os dois
  SLOs são cumpridos. Essa é a régua para comparar os cenários seguintes.
- **Caos de latência:** os 180 ms extras em 20% das requisições levam o p95
  a 232 ms. O SLO de latência falha mesmo com disponibilidade em 100%: um
  serviço pode estar "de pé" e ainda assim violar a experiência prometida.
- **Caos de erro sem fallback:** 6% de falhas na origem geram 18 erros em 200
  requisições, disponibilidade de 91% e burn rate 9. O runbook recomendado é
  alerta e mitigação.
- **Fallback de leituras:** o fallback transforma metade das leituras
  afetadas em sucesso com latência menor, reduzindo erros de 18 para 8 e burn
  rate de 9 para 4. Ainda não cumpre 99%, mas mostra que a mitigação contém
  parte do impacto.
- **Hipótese de estado estável:** só o baseline mantém a hipótese; os cenários
  de caos a quebram, o que é exatamente o esperado de um experimento que
  revela fragilidade.
- **Por que isso é caos e não só teste de erro:** a hipótese, a injeção e a
  medição estão no mesmo cenário reproduzível; mudar a semente ou o percentual
  de injeção permite explorar novos limites sem alterar o código do serviço.

## Integração no `armazem-service`

O experimento de caos do serviço injeta latência e erro nas operações reais,
coleta as durações observadas e calcula p95, disponibilidade, burn rate e ação
com o mesmo contrato de `armazem-obs`. A CLI e o protocolo v2 controlam o
experimento.

```rust showLineNumbers
servico.iniciar_caos(cenario_caos_padrao(), 42);
let _ = servico.obter(&chave);
let resultado = servico.finalizar_caos()?;
assert_eq!(resultado.requisicoes, 1);
assert!(!resultado.acao.is_empty());
```

Na CLI ficam `caos iniciar` e `caos parar`; no servidor v2 ficam
`CAOS_INICIAR` e `CAOS_PARAR`. O kill switch de feature flag desliga a
injeção sem encerrar o serviço, e o teste de integração confirma que o
resultado usa requisições reais e é reproduzível com a mesma semente.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| experimentar caos sem hipótese nem métrica | ninguém sabe se o sistema resistiu | definir estado estável e SLO antes da injeção |
| injetar falha em todo o cluster | incidente real sem plano de reversão | limitar raio de explosão e ter kill switch |
| usar carga real de produção sem aviso | métricas poluídas e risco de queda | ambiente isolado, dados representativos e janela combinada |
| esquecer fallback de escrita | queda total em falha de dependência | limitar fallback ao que é seguro (leitura/cache) |
| tratar qualquer aumento de erro como incidente | fadiga de alertas | alertar por burn rate em janelas adequadas |
| postmortem com culpado | pessoas escondem informação | postmortem sem culpa focado em sistema e ação |
| postmortem sem ação com dono | aprendizado não vira mudança | ações mensuráveis com responsável e prazo |
| experimento não reproduzível | não dá para repetir o bug | semente fixa, cenário versionado e comparação com baseline |

## Resumo

- Experimento de caos tem hipótese de estado estável, injeção controlada,
  raio de explosão limitado, observação por métricas/SLO e reversão.
- Teste de carga tem tipos diferentes (smoke, baseline, stress, soak, spike);
  cada um responde a uma pergunta e tem ambiente adequado.
- Burn rate transforma SLO em prioridade operacional e ação de runbook.
- Incidente e postmortem sem culpa geram ações de prevenção e testes de
  regressão.

No [laboratório](./6-laboratorio.md), você implementa tracing, métricas,
logs/flags e operação/caos em quatro etapas cumulativas com testes
determinísticos.

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="5-caos-carga-slo-incidentes"
/>
