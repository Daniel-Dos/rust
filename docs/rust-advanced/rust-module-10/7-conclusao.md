---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 10

Você fechou a trilha avançada transformando o `armazem` em um sistema que não
só funciona, mas sabe dizer se está saudável, por que está lento e como agir
quando algo falha. O crate `armazem-obs` reúne tracing W3C, métricas e SLO,
logs correlacionados, auditoria, feature flags, operação e caos em código
determinístico.

## O que você aprendeu

- **Três pilares, uma história.** Logs dizem o que aconteceu, métricas medem o
  agregado e traces mostram o caminho da requisição. `trace_id` e `span_id`
  conectam os três; sem correlação, são ilhas de dados.
- **Contexto W3C e amostragem.** `traceparent` tem versão, trace-id,
  parent-id e flags; o bit de amostragem viaja junto para que o trace não
  fique pela metade. O filho herda `trace_id` e a decisão do pai.
- **Métricas com tipo e cardinalidade certos.** Contador para totais, gauge
  para valores instantâneos e histograma para distribuição. Rótulos criam
  séries; identidade de usuário pertence a log/trace, não a métrica.
- **RED, USE e SLO.** RED mede o serviço, USE mede o recurso. SLI é a medida,
  SLO é o alvo, orçamento de erro é a margem e burn rate é a velocidade de
  consumo; alertar por burn rate é mais acionável que alertar por valor bruto.
- **Logs, auditoria e flags.** Log estruturado usa evento estável, campos
  correlacionados e redação antes de sair do processo. Auditoria é separada,
  não é amostrada e registra ator, ação, recurso e resultado. Feature flags
  usam decisão determinística com kill switch, override e bucket percentual.
- **Operação explícita.** Liveness é local; readiness depende do estado e das
  dependências obrigatórias; drenagem espera requisições em voo; dependência
  opcional gera degradação, não queda.
- **Caos e aprendizado.** Experimento de caos tem hipótese de estado estável,
  injeção controlada, raio de explosão, observação por SLO e reversão.
  Incidente vira postmortem sem culpa com ações e testes de regressão.
- **Integração no serviço.** `armazem-service` aplica os sinais e a operação
  nas requisições reais; o protocolo v2 expõe saúde, métricas, importação e
  caos; o perfil rápido do WAL usa `armazem-fast`; e o cluster TCP do Módulo
  09 continua funcionando atrás da mesma porta `Armazem`.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Qual a diferença entre log, métrica e trace?</summary>

Log registra um evento discreto com campos; métrica agrega valores numéricos
ao longo do tempo; trace representa o caminho causal de uma requisição em uma
árvore de spans. Eles se complementam e são correlacionados por `trace_id` e
`span_id`.

</details>

<details>
<summary>2. Por que o filho deve herdar a flag de amostragem do pai?</summary>

Porque a decisão de coletar o trace foi tomada uma vez na raiz. Se cada
serviço sorteasse de novo, um serviço poderia gravar spans e o seguinte
descartar, deixando o trace incompleto. A flag `sampled` no `traceparent`
propaga a decisão de forma consistente.

</details>

<details>
<summary>3. Quando usar histograma em vez de média?</summary>

Quando a cauda importa. A média esconde picos ruins; o histograma guarda a
distribuição em baldes e permite estimar p50, p95 e p99. Escolha os limites
perto do SLO para não perder resolução na faixa crítica.

</details>

<details>
<summary>4. Por que <code>trace_id</code> não pode ser rótulo de métrica?</summary>

Porque cada trace gera uma combinação única de rótulos e, portanto, uma nova
série temporal. O custo de memória, disco e indexação no coletor explode.
`trace_id` pertence a log e trace; métricas devem agregar por rótulos de
baixa cardinalidade, como rota, método e status.

</details>

<details>
<summary>5. O que é burn rate e como ele vira alerta?</summary>

Burn rate mede quantas vezes o orçamento de erro está sendo consumido por
unidade de tempo. Burn rate 1 gasta o orçamento no ritmo da janela; 4 gasta
quatro vezes mais rápido. Alertas definem limiares em janelas curtas e longas
e cada faixa leva a uma ação do runbook.

</details>

<details>
<summary>6. Por que auditoria não pode ser amostrada nem depender do nível de log?</summary>

Porque auditoria registra responsabilidade e conformidade: todo evento
relevante precisa estar presente e íntegro. Se dependesse de log de
aplicação, um filtro de nível ou amostragem poderia apagar a prova de uma
ação administrativa.

</details>

<details>
<summary>7. Qual a diferença entre liveness e readiness?</summary>

Liveness pergunta se o processo está vivo e fazendo progresso local; não deve
depender de banco ou cache, senão uma falha externa reinicia processo
saudável. Readiness pergunta se pode receber tráfego agora; cai quando o
serviço está iniciando, drenando ou quando falta uma dependência obrigatória.

</details>

<details>
<summary>8. Quais são as partes de um bom experimento de caos?</summary>

Hipótese de estado estável, injeção de falha controlada e reversível, raio de
explosão limitado, observação por métricas/SLO/traces e registro de
aprendizado. Sem hipótese não há critério; sem reversão e escopo vira
incidente sem controle.

</details>

<ModuleCertificate
    moduleId="rust-advanced-module-10"
    moduleName="Módulo 10: Observabilidade, operação e caos"
/>

:::tip[Parabéns por concluir todas as fases do curso]

Se você percorreu a trilha básica, a intermediária e a avançada até aqui,
parabéns pela dedicação: você concluiu todas as fases do curso, do básico ao
avançado, e o `armazem` termina integrado com WAL, protocolo binário v2,
cluster TCP, observabilidade e operação no serviço real.

As três trilhas terminam por aqui, mas a seção **[Extra](/extras)** já está no ar para
quem quiser continuar estudando.

:::

## O que vem depois

A trilha avançada está completa e o workspace do módulo já termina com o
`armazem` integrado: CLI e servidor compartilham `armazem-service`, o cluster
roda em TCP, o perfil rápido está ativo e a observabilidade instrumenta as
operações reais. O próximo passo é o
[projeto final opcional](../projeto-final.md), que consolida esse serviço como
entregável de portfólio, com documentação, ADRs e rubrica. Depois dele, você
pode seguir para o módulo extra
[IA em Rust com Rig](../../rust-extra/ia/estrutura.md) e continuar a partir do
projeto `estante`. Consulte a [ementa completa](../conteudo.md) e a
[estrutura da trilha](../estrutura.md).
