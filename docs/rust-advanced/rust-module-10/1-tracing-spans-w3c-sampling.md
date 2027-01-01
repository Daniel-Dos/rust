---
sidebar_position: 1
sidebar_label: 1. Traces e contexto W3C
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Traces, spans, contexto W3C e amostragem

## Objetivo

- diferenciar logs, métricas e traces e explicar quando cada sinal responde
  melhor a uma pergunta;
- modelar trace, span, pai, filhos, atributos e status;
- gerar, validar e propagar `traceparent` no padrão W3C Trace Context;
- tomar uma decisão de amostragem consistente entre serviços.

## Os três pilares da observabilidade

<LessonFigure
    name="rapido"
    alt="Ferris seguindo três trilhas de um mesmo pedido: uma lista de logs, um gráfico de métricas e uma árvore de spans conectados por trace_id."
    caption="Logs contam o que aconteceu, métricas mostram o agregado e traces mostram o caminho de uma requisição entre serviços."
    size="small"
    align="right"
/>

**Observabilidade** é a capacidade de responder perguntas sobre o comportamento
interno de um sistema a partir dos sinais que ele emite. **Monitoramento** é
um recorte menor: saber que um valor cruzou um limiar predefinido. Em um
sistema distribuído, o monitoramento sozinho não basta, porque o problema
costuma atravessar vários processos e você precisa seguir o mesmo pedido por
todos eles.

Os três sinais principais não competem entre si:

| Sinal | O que é | Pergunta que responde | Custo típico |
| --- | --- | --- | --- |
| log | registro discreto de um evento | o que aconteceu nesta requisição, com quais campos? | alto por evento, cuidado com volume e PII |
| métrica | série numérica agregada ao longo do tempo | quantas requisições, qual taxa de erro, qual latência? | baixo, mas limitado por rótulos |
| trace | histórico causal de uma requisição com spans | por onde passou, onde demorou, qual serviço falhou? | médio, depende de amostragem |

A correlação é o que torna os três úteis juntos: um log carrega `trace_id` e
`span_id`, uma métrica agrega por rota e status, e o trace permite saltar para
os spans de cada serviço. Sem identificadores compartilhados, você tem três
ilhas de dados e nenhuma história.

## Trace, span e árvore

Um **trace** representa uma operação fim a fim, por exemplo uma requisição do
cliente até o banco de dados. Um **span** representa uma unidade de trabalho
dentro do trace, como receber a requisição HTTP, consultar o cache ou executar
uma query. Todo span tem:

| Campo | O que é | Para que serve |
| --- | --- | --- |
| `trace_id` | identificador de 16 bytes (32 hex) compartilhado pelo trace | correlacionar todos os spans e logs do mesmo pedido |
| `span_id` | identificador de 8 bytes (16 hex) deste span | identificar a operação na árvore e nos logs |
| span pai | `span_id` do chamador, opcional na raiz | montar a árvore e medir tempo por etapa |
| nome | operação lógica, como `http.request` ou `db.query` | agrupar spans do mesmo tipo |
| início e duração | tempo de parede e duração | descobrir onde o tempo foi gasto |
| atributos | pares chave-valor de baixo custo | filtrar e agregar por rota, status, tabela |
| status | `Ok` ou `Erro` | destacar falhas na árvore |
| eventos | marcos pontuais dentro do span | registrar exceção, retry ou cache miss |

A árvore de spans deve ser **causal**: o span filho é criado enquanto o pai
está ativo e herda `trace_id` e `span_id` do pai como referência. Se um
serviço chama outro via HTTP, o cliente injeta o contexto no cabeçalho
`traceparent`; o servidor extrai o cabeçalho e usa o `span_id` recebido como
pai do novo span.

## O formato W3C `traceparent`

O W3C Trace Context define um cabeçalho portável entre linguagens e
fornecedores. O `traceparent` tem quatro partes separadas por hífen:

```text
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
versao     trace_id (32 hex)          span_id (16 hex)     flags
```

| Parte | Exemplo | Regra |
| --- | --- | --- |
| versão | `00` | versão do formato; este módulo aceita `00` |
| trace-id | `4bf92f3577b34da6a3ce929d0e0e4736` | 32 hex lowercase, proibido tudo zero |
| parent-id | `00f067aa0ba902b7` | 16 hex lowercase, proibido tudo zero |
| trace-flags | `01` | 1 byte em hex; bit 0 indica amostrado |

O bit de flag (`01` para amostrado, `00` para não amostrado) é a **decisão de
amostragem propagada**. Se o serviço A decidiu coletar aquele trace, ele envia
`01`; os serviços B e C herdam a decisão e não precisam sortear de novo. Isso
é o que evita traces pela metade, em que o primeiro serviço grava spans e o
seguinte descarta.

```rust showLineNumbers
let contexto = TraceContext::novo(trace_id, span_id, true);
let cabecalho = contexto.traceparent();
let extraido = TraceContext::extrair(&cabecalho)?;
assert_eq!(extraido, contexto);
let filho = extraido.filho(novo_span_id);
assert_eq!(filho.trace_id, extraido.trace_id);
assert_eq!(filho.sampled, extraido.sampled);
```

A validação deve rejeitar cedo: número errado de partes, versão desconhecida,
hex com maiúsculas (o padrão exige lowercase), IDs zero, flags com tamanho
errado. Se o cabeçalho for inválido, o serviço pode iniciar um trace novo em
vez de propagar lixo; o importante é não interpretar parcialmente um
`traceparent` malformado.

## Estratégias de amostragem

Guardar 100% dos traces em alto volume é caro. A amostragem precisa ser
consistente e registrada para não distorcer métricas operacionais:

| Estratégia | Como decide | Vantagem | Cuidado |
| --- | --- | --- | --- |
| sempre (100%) | coleta todos os traces | diagnóstico completo | custo alto em produção |
| amostragem de cabeça | decide na raiz, propaga flag | barata e consistente | pode perder eventos raros |
| amostragem por taxa determinística | hash do `trace_id` mod denominador | reproduzível, sem RNG global | ainda pode perder raros |
| amostragem de cauda | decide depois de ver o trace completo | preserva erros e lentos | exige buffer e agregador |
| prioridade para erro | coleta sempre status de erro | investigação de incidentes | precisa de cliente compatível |

```mermaid
sequenceDiagram
    accTitle: Propagacao de contexto entre servicos
    accDescr: O gateway cria o trace e decide amostrar, enviando o traceparent ao servico de pedidos. O servico extrai o contexto, cria um span filho e repassa o mesmo trace_id e a mesma flag ao banco de dados. Assim todos os spans e logs do pedido compartilham o mesmo trace_id.
    participant C as Cliente
    participant G as Gateway
    participant P as Pedidos
    participant D as Banco
    C->>G: GET /pedidos/42
    G->>G: cria trace_id e span_id, sampled=true
    G->>P: traceparent: 00-trace-span-01
    P->>P: extrai contexto, cria span filho
    P->>D: traceparent com mesmo trace_id
    D-->>P: query concluida
    P-->>G: resposta
    G-->>C: resposta
```

No exemplo executável, a decisão de amostragem usa o primeiro `u64` do
`trace_id` módulo o denominador. É uma função pura do identificador: o mesmo
trace sempre recebe a mesma decisão, sem estado compartilhado e sem depender
de sorte.

## Exemplo executável

O exemplo cria um trace raiz, um span filho de banco de dados e um span de
cache com erro, gera e extrai `traceparent`, propaga a flag de amostragem e
testa entradas inválidas:

<InteractiveCodeSnippet
    src="code/mod28/tracing_w3c.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
trace_id=4bf92f3577b34da6a3ce929d0e0e4736
traceparent_raiz=00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
traceparent_filho=00-4bf92f3577b34da6a3ce929d0e0e4736-b7ad6b7169203331-01
contexto_extraido_igual=true
spans=3 arvore=00f067aa0ba902b7 -> b7ad6b7169203331
span_erro: nome=cache.get duracao_ms=8 status=Erro
span_filho: nome=db.query duracao_ms=35 status=Ok atributos={"db.rows": "3", "db.system": "postgres"}
amostragem: raiz_sampled=true decisao_1_em_2=true filho_herdou=true
flags: traceparent_nao_amostrado=00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-00 filho_sampled=false
traceparent_sem_flags=Err(FormatoInvalido)
versao_nao_suportada=Err(VersaoNaoSuportada("01"))
trace_id_zero=Err(TraceIdInvalido)
```

O que observar:

- **Raiz e filho:** o trace raiz tem `span_id=00f067aa0ba902b7`; o filho usa
  o mesmo `trace_id`, muda o `span_id` e mantém a flag `01`. O `traceparent`
  é a forma compacta de passar isso pela rede.
- **Extração:** `TraceContext::extrair` devolve um contexto igual ao que foi
  serializado. Em produção, o servidor chama essa função no cabeçalho de
  entrada e coloca o `span_id` recebido como pai.
- **Span de erro:** `cache.get` termina com status `Erro` e atributo
  `cache.hit=false`; o status não muda o `trace_id` nem o `span_id`, apenas
  marca aquele span na árvore.
- **Propagação da amostragem:** quando o contexto raiz tem `sampled=false`,
  o filho também tem `sampled=false` e o `traceparent` termina em `00`. Os
  serviços seguintes não precisam repetir a decisão.
- **Validação:** `traceparent` sem as flags, versão `01` e `trace_id` todo
  zero falham com erros específicos. Aceitar qualquer string obrigaria o resto
  do sistema a lidar com lixo.

## Integração no `armazem-service`

No workspace do Módulo 10, o contexto W3C deixou de ser só exemplo e passou a
ser usado em toda operação do serviço. O `Servico` cria ou continua o contexto
a partir do `traceparent`, o decorator registra span e log correlacionado e o
protocolo v2 extrai o cabeçalho antes de decodificar a operação.

```rust showLineNumbers
let contexto = servico.contexto(Some(traceparent))?;
servico.inserir_ctx(&contexto, chave, valor)?;
let span = servico.spans().pop().expect("span da operação");
assert_eq!(span.contexto.trace_id, contexto.trace_id);
```

O protocolo usa `FLAG_TRACE` e o cliente expõe `--trace`. O servidor registra
`armazem.inserir`, `armazem.obter`, `armazem.remover` e `armazem.listar` com
`trace_id` e `span_id`; o teste de integração do cliente confirma que o
`traceparent` chega ao serviço. O `Tracer` e o `Logger` continuam sendo
contratos didáticos de `armazem-obs`, agora ligados ao caminho real.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| gerar novo `trace_id` em cada serviço | pedido aparece como vários traces desconexos | extrair `traceparent` e herdar o `trace_id` |
| não propagar o bit de amostragem | trace pela metade em um serviço e completo em outro | herdar `sampled` no contexto filho |
| validar `traceparent` de forma frouxa | ID inválido ou versão errada passa adiante | validar partes, hex lowercase, tamanho e zero |
| criar span sem pai em chamada interna | árvore sem causalidade e tempo atribuído errado | usar o span ativo como pai |
| registrar atributos de alta cardinalidade no trace | custo e volume explosivos no coletor | limitar atributos a rotas, status e IDs controlados |
| usar amostragem aleatória independente por serviço | decisões divergentes no mesmo trace | decidir na raiz ou usar hash determinístico de `trace_id` |
| confundir trace com log | perde a visão de árvore ou o detalhe do evento | usar trace para caminho, log para evento correlacionado |

## Resumo

- Logs, métricas e traces respondem perguntas diferentes; `trace_id` e
  `span_id` conectam os três.
- Trace é uma árvore de spans com `trace_id` de 16 bytes, `span_id` de 8
  bytes, pai, atributos, status e duração.
- `traceparent` W3C tem versão, trace-id, parent-id e flags; a flag de
  amostragem deve ser propagada para não quebrar traces.
- Amostragem por hash determinístico é reproduzível e barata; amostragem de
  cauda preserva casos raros ao custo de buffering.

Depois de seguir o caminho de uma requisição, você precisa medir o serviço
como um todo. A próxima aula trata de métricas, histogramas, RED, USE e SLO:
[Métricas, histogramas, cardinalidade e SLO](./2-metricas-histogramas-slo.md).

<LessonComplete
    moduleId="rust-advanced-module-10"
    lessonId="1-tracing-spans-w3c-sampling"
/>
