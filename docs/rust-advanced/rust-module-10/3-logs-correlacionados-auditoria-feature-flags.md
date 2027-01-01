---
sidebar_position: 3
sidebar_label: 3. Logs, auditoria e feature flags
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Logs correlacionados, auditoria e feature flags

## Objetivo

- diferenciar log de aplicação, log de erro e trilha de auditoria;
- emitir logs estruturados com `trace_id` e `span_id` e filtrar por nível;
- redigir dados sensíveis antes de gravar o log;
- usar feature flags com rollout determinístico, override e kill switch sem
  transformar flag em dívida técnica.

## Log estruturado, não texto solto

<LessonFigure
    name="erros"
    alt="Ferris lendo uma linha de log JSON com campos de tempo, nível, trace_id e campos redigidos, ao lado de um arquivo de auditoria separado."
    caption="Log é evento para diagnóstico; auditoria é registro de responsabilidade. Os dois têm contratos e públicos diferentes."
    size="small"
    align="right"
/>

Um log de aplicação conta o que aconteceu em um ponto do código. Quando ele é
texto livre, cada serviço inventa um formato, fica difícil filtrar por campo
e a correlação com trace e métrica depende de expressão regular. Um log
**estruturado** é um objeto com campos estáveis:

```text
{"ts":1000,"nivel":"INFO","evento":"requisicao.recebida","trace_id":"4bf92f3577b34da6a3ce929d0e0e4736","span_id":"b7ad6b7169203331","campos":{"rota":"/pedidos","usuario":"u-01"}}
```

Campos recomendados e seu papel:

| Campo | O que é | Por que importa |
| --- | --- | --- |
| `ts` | timestamp em milissegundos | ordenar eventos e medir intervalos |
| `nivel` | `DEBUG`, `INFO`, `WARN` ou `ERROR` | filtrar ruído e priorizar investigação |
| `evento` | nome estável em ponto separado por ponto | agrupar e alertar sem depender do texto da mensagem |
| `trace_id` e `span_id` | contexto do trace | saltar do log para a árvore de spans e correlação |
| `campos` | dados específicos do evento | diagnóstico com baixo custo de busca |

O nível mínimo deve ser configurável por ambiente. Em produção, `DEBUG` fica
desligado por padrão para não gerar volume e custo; `INFO` registra marcos de
negócio, `WARN` registra degradação recuperável e `ERROR` registra falha que
afeta a operação. Um bom evento tem nome estável e campos pensados para
consulta, não uma frase que só um humano entende.

## Redação, PII e privacidade

Logs são copiados para sistemas de busca e muitas vezes ficam retidos por
semanas. Senha, token, cartão, CPF, e-mail e payload completo de cliente não
devem aparecer neles. A redação precisa acontecer **antes** de o log sair do
processo:

```rust showLineNumbers
let chave_minuscula = chave.to_ascii_lowercase();
let sensivel = ["senha", "token", "cartao", "cpf", "segredo", "secret"]
    .iter()
    .any(|termo| chave_minuscula.contains(termo));
if sensivel {
    "***".to_owned()
} else {
    escapar(valor)
}
```

Mascarar por nome de campo é uma primeira barreira, não a única. Não registre
o corpo inteiro da requisição em log de depuração; prefira campos escolhidos.
Para auditoria, registre quem fez, o quê, em qual recurso, quando e com qual
resultado, sem copiar o conteúdo sensível do recurso.

## Auditoria não é log de depuração

Os dois parecem JSON, mas têm contratos diferentes:

| Aspecto | Log de aplicação | Trilha de auditoria |
| --- | --- | --- |
| Objetivo | diagnosticar comportamento e erro | provar responsabilidade e conformidade |
| Quem lê | desenvolvedor e SRE | segurança, auditoria e operação |
| Retenção | curta a média, amostrável | longa, protegida contra alteração |
| Volume | alto | baixo e seletivo |
| Campos | nível, evento, trace, contexto técnico | ator, ação, recurso, resultado, timestamp |
| Pode ser amostrado? | sim | não; eventos de auditoria não podem ser perdidos |

Separe os dois destinos: uma linha de auditoria não deve desaparecer porque o
nível mínimo de log foi alterado para `ERROR` ou porque o coletor amostrou
logs. No exemplo, `Logger` e `Auditoria` têm estruturas e vetores separados.

## Feature flags: liberar com controle

Uma **feature flag** é uma chave de decisão em tempo de execução que permite
ligar, desligar ou liberar uma funcionalidade para um subconjunto de usuários
sem novo deploy. Bons usos incluem rollout gradual, kill switch de emergência
e experimento controlado. A decisão precisa ser **determinística** por
usuário: o mesmo usuário deve ver a mesma experiência enquanto a flag não
mudar.

| Estratégia | O que é | Quando usar | Cuidado |
| --- | --- | --- | --- |
| liga/desliga global | valor único para todos | lançamento controlado e kill switch | não mede impacto gradual |
| rollout percentual | hash determinístico de `flag:usuario` mod 100 | liberar 1%, 10%, 50% | precisa de hash estável e documentado |
| override por usuário | lista específica de ativos/inativos | suporte, beta, correção de incidente | pode esconder bug em massa |
| segmento | regra por tenant, região ou plano | clientes enterprise, país | exige catálogo de segmentos confiável |
| experimento A/B | variantes com métrica de sucesso | testar hipótese de produto | precisa de análise estatística e limpeza |

O fluxo de decisão típico é: kill switch desliga tudo e tem prioridade; depois
vem override explícito; depois o bucket percentual; por fim, o padrão fora do
rollout. Toda mudança de flag deve gerar evento de auditoria e toda flag deve
ter data de remoção: flags esquecidas viram código morto e combinam de formas
inesperadas.

```mermaid
flowchart TD
    accTitle: Decisao de feature flag e destino dos logs
    accDescr: A requisicao gera log estruturado com trace_id e span_id. Antes de gravar, campos sensiveis sao mascarados. Acoes administrativas vao para trilha de auditoria separada. A decisao de uma feature flag verifica kill switch, override, bucket percentual e padrao, nessa ordem.
    REQ["Requisicao"] --> LOGA["Log estruturado<br/>com trace_id e span_id"]
    LOGA --> RED["Redacao de campos sensiveis"]
    RED --> DEST["Destino de logs"]
    ADM["Acao administrativa"] --> AUD["Trilha de auditoria"]
    FLAG["Feature flag"] --> KILL{"Kill switch?"}
    KILL -->|"sim"| OFF["Desligado"]
    KILL -->|"nao"| OVR{"Override?"}
    OVR -->|"sim"| DEC["Valor do override"]
    OVR -->|"nao"| BUCKET{"Bucket < percentual?"}
    BUCKET -->|"sim"| ON["Ligado"]
    BUCKET -->|"nao"| FORA["Desligado fora do rollout"]
```

## Exemplo executável

O exemplo emite logs `INFO`, `WARN` e `ERROR` correlacionados ao mesmo trace,
descarta um `DEBUG` pelo nível mínimo, redige senha e cartão, registra duas
linhas de auditoria separadas e testa rollout, override e kill switch:

<InteractiveCodeSnippet
    src="code/mod28/logs_auditoria.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
log: {"ts":1000,"nivel":"INFO","evento":"requisicao.recebida","trace_id":"4bf92f3577b34da6a3ce929d0e0e4736","span_id":"b7ad6b7169203331","campos":{"cartao":"***","rota":"/pedidos","senha":"***","usuario":"u-01"}}
log: {"ts":1005,"nivel":"WARN","evento":"dependencia.lenta","trace_id":"4bf92f3577b34da6a3ce929d0e0e4736","span_id":"b7ad6b7169203331","campos":{"atraso_ms":"180","dependencia":"cache"}}
log: {"ts":1010,"nivel":"ERROR","evento":"dependencia.falhou","trace_id":"4bf92f3577b34da6a3ce929d0e0e4736","span_id":"b7ad6b7169203331","campos":{"dependencia":"storage","erro":"timeout"}}
logs_emitidos=3 descartados_por_nivel=1
auditoria: {"ts":1001,"ator":"u-01","acao":"alterar_flag","recurso":"flag:checkout_novo","resultado":"ok"}
auditoria: {"ts":1050,"ator":"admin","acao":"criar_snapshot","recurso":"snapshot:4","resultado":"ok"}
eventos_auditoria=2
rollout_20_habilitados={"u-02", "u-05", "u-06"} decisoes=[("u-01", false, ForaDoRollout), ("u-02", true, Rollout), ("u-03", false, ForaDoRollout), ("u-04", false, ForaDoRollout), ("u-05", true, Rollout), ("u-06", true, Rollout)]
override_u_05=(true, Override)
kill_switch_u_01=(false, KillSwitch)
```

O que observar:

- **Correlação:** os três logs carregam o mesmo `trace_id` e o mesmo
  `span_id`, então aparecem juntos na investigação do trace.
- **Redação:** `senha` e `cartao` aparecem como `***`; o valor original nunca
  chega ao vetor de linhas. Um teste que procure `"segredo"` na saída falharia
  se a redação fosse removida.
- **Nível mínimo:** o `DEBUG` de `cache.miss` é descartado e o contador
  `descartados_por_nivel` fica em 1. Não houve custo de montar a linha.
- **Auditoria separada:** as duas linhas de auditoria têm ator, ação, recurso
  e resultado; elas não passam pelo filtro de nível do `Logger`.
- **Rollout:** a flag de 20% habilita `u-02`, `u-05` e `u-06`; a decisão é
  repetível. O override de `u-05` tem origem `Override`; o kill switch desliga
  todos, inclusive `u-05`, e devolve origem `KillSwitch`.
- **Prioridade:** o kill switch vem antes do override; override vem antes do
  bucket. Essa ordem precisa estar documentada e testada para não surpreender
  em um incidente.

## Integração no `armazem-service`

Logs, auditoria e feature flags são usados pelo serviço e pela CLI. O
decorator grava logs correlacionados em cada operação; operações
administrativas vão para `Auditoria`; `FeatureFlags` mantém o kill switch que
desliga a injeção de caos.

```rust showLineNumbers
servico.registrar_auditoria("cli", "degradar", "modo:somente_leitura", "ok");
let (ativa, origem) = servico.flag_decisao("cli");
servico.kill_switch();
let logs = servico.logs();
assert!(!servico.auditoria().is_empty());
```

A CLI expõe `auditar`, `flags`, `somente-leitura` e `normal`; o servidor v2
expõe `CAOS_INICIAR`, `CAOS_PARAR` e registra auditoria das ações
administrativas. O log do serviço continua usando `Logger` com redação de PII
e correlação por `trace_id` e `span_id`.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| logar texto livre com interpolação | campos impossíveis de filtrar e custo de busca | usar evento estável e campos estruturados |
| esquecer `trace_id`/`span_id` no log | não dá para correlacionar com trace e métrica | propagar contexto e incluir nos campos |
| mascarar só depois de gravar | segredo já foi persistido ou enviado | redigir antes de adicionar à saída |
| usar log de aplicação como auditoria | filtro de nível ou amostragem perde evento legal | destino separado, retenção longa e sem amostragem |
| rollout com `rand()` por requisição | usuário alterna de variante a cada chamada | hash determinístico de `flag:usuario` |
| kill switch ausente | incidente exige deploy para desligar função | flag com kill switch testado e auditado |
| flag eterna | combinam estados e ninguém lembra por que existe | registrar dono, data de remoção e auditoria de mudança |

## Resumo

- Logs estruturados usam campos estáveis (`ts`, `nivel`, `evento`,
  `trace_id`, `span_id`, `campos`) e permitem filtro e correlação.
- Redação de senha, token, cartão e PII acontece antes de o log sair do
  processo.
- Auditoria é separada dos logs de aplicação, não é amostrada e guarda ator,
  ação, recurso e resultado.
- Feature flags usam decisão determinística por usuário, com ordem explícita:
  kill switch, override, bucket percentual e padrão.

Medir e registrar não adianta se o serviço não sabe quando está pronto para
receber tráfego nem como degradar. A próxima aula modela esse ciclo de vida:
[Readiness, liveness, degradação e runbooks](./4-operacao-readiness-carga-runbooks.md).

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="3-logs-correlacionados-auditoria-feature-flags"
/>
