---
sidebar_position: 1
sidebar_label: 1. Replicação e log indexado
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Replicação líder-seguidor e log indexado

## Objetivo

- explicar o que é replicação de máquina de estados e por que a ordem dos
  comandos importa;
- modelar um log com entrada, índice, termo, `commit_index` e
  `applied_index`;
- entender por que uma escrita só é confirmada depois de maioria e por que um
  nó isolado não pode confirmar sozinho;
- recuperar um seguidor atrasado reenviando as entradas que faltam.

## O que é replicação de máquina de estados

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um líder e dois seguidores com cópias de um log numerado, mostrando o líder anexando uma entrada e os seguidores confirmando."
    caption="Se todos os nós aplicam os mesmos comandos na mesma ordem, todos chegam ao mesmo estado."
    size="small"
    align="right"
/>

No Módulo 05 você tornou o `armazem` durável em um arquivo local com WAL,
`fsync` e snapshot. No Módulo 08 você aprendeu a repetir requisições com
idempotência, usar quórum e rejeitar líderes antigos com fencing. Agora o
próximo passo é manter **cópias do mesmo estado em vários nós**.

A técnica se chama **replicação de máquina de estados**: cada nó executa uma
máquina determinística (o mapa chave-valor) e recebe a mesma sequência de
comandos, na mesma ordem. Se o comando é `inserir("a", "1")` no índice 1 e
`inserir("b", "2")` no índice 2, todos os nós que aplicarem essa sequência
terminam com `a=1, b=2`. O problema deixa de ser "copiar bytes" e vira
**concordar sobre a ordem e sobre quais entradas estão confirmadas**.

Há dois papéis básicos neste primeiro momento:

| Papel | O que é | O que faz |
| --- | --- | --- |
| líder | único nó que aceita escritas na configuração atual | anexa a entrada ao log, replica para seguidores e confirma com maioria |
| seguidor | nó que copia o log do líder | aceita entradas na ordem do líder e aplica até `commit_index` |

Na Aula 2, o papel de líder será escolhido por eleição. Por enquanto, o líder
é fixo (o nó 0) para você focar no caminho da entrada: anexar, replicar,
confirmar e aplicar.

## O log: índice, termo, commit e aplicado

Uma entrada do log precisa de três informações para ser inequívoca:

| Campo | O que é | Para que serve |
| --- | --- | --- |
| `indice` | posição crescente no log, começando em 1 | ordenar as entradas e comparar logs entre nós |
| `termo` | geração do líder que criou a entrada | detectar líderes antigos e conflitos entre logs |
| `comando` | operação a aplicar na máquina de estados | transformar o estado quando a entrada for aplicada |

Além das entradas, cada nó guarda dois contadores diferentes:

- **`commit_index`**: maior índice que a maioria do cluster confirmou. Uma
  entrada confirmada não pode mais ser perdida nem trocada por outra.
- **`applied_index`**: maior índice que já foi executado na máquina de
  estados local. Ele é sempre menor ou igual ao `commit_index`; a diferença
  entre os dois é o trabalho que o nó ainda tem para aplicar.

Essa separação é essencial para o snapshot da Aula 3: o `applied_index` diz
até onde o estado local corresponde ao log, e o snapshot guarda exatamente
esse estado junto com o índice coberto.

```mermaid
sequenceDiagram
    accTitle: Caminho de uma entrada no log replicado
    accDescr: O cliente pede uma escrita ao líder. O líder anexa a entrada no próximo índice com seu termo, envia para os seguidores, recebe confirmações e, ao atingir maioria, avança commit_index. Líder e seguidores aplicam as entradas até applied_index.
    participant C as Cliente
    participant L as Líder
    participant S1 as Seguidor 1
    participant S2 as Seguidor 2
    C->>L: inserir("a", "1")
    L->>L: anexa índice=1, termo=1
    L->>S1: AppendEntries(1, termo=1)
    L->>S2: AppendEntries(1, termo=1)
    S1-->>L: OK
    S2-->>L: OK
    Note over L: maioria (2 de 3)
    L->>L: commit_index=1, applied_index=1
    L-->>C: confirmado
    L->>S1: commit_index=1
    L->>S2: commit_index=1
```

Quando um seguidor está particionado, o líder não recebe a confirmação dele,
mas ainda pode confirmar se sobrar maioria (o líder mais um seguidor em um
cluster de três). A entrada fica no log do líder e o seguidor atrasado
recebe as pendências quando a partição termina. O contrário também importa:
se o líder ficar com minoria, ele **não pode confirmar** a entrada, mesmo que
a tenha anexado ao próprio log.

## Exemplo executável

O exemplo abaixo simula um cluster de três nós com líder fixo, partição de
nós e sincronização. Ele imprime `commit_index` e `applied_index` do líder e
dos seguidores:

<InteractiveCodeSnippet
    src="code/mod27/replicacao_log.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
escrita 1 commitada em indice=1: lider(indice=1, commit=1, applied=1, estado={"a": "1"}) seg1(indice=1, applied=1) seg2(indice=1, applied=1)
escrita 2 com no 2 particionado, indice=2: lider(indice=2, commit=2, applied=2, estado={"a": "1", "b": "2"}) seg1(indice=2, applied=2) seg2(indice=1, applied=1)
no 2 curado e sincronizado: lider(indice=2, commit=2, applied=2, estado={"a": "1", "b": "2"}) seg1(indice=2, applied=2) seg2(indice=2, applied=2)
escrita 3 sem maioria: Err("sem quorum: entrada ficou sem commit")
lider manteve entrada sem commit: lider(indice=3, commit=2, applied=2, estado={"a": "1", "b": "2"}) seg1(indice=2, applied=2) seg2(indice=2, applied=2)
maioria voltou e entrada pendente commitou: lider(indice=3, commit=3, applied=3, estado={"a": "1", "b": "2", "c": "3"}) seg1(indice=3, applied=3) seg2(indice=3, applied=3)
ultimo_termo_do_lider=1 e seguidores_aplicaram=2
```

O que observar:

- **Primeira escrita:** o líder anexa no índice 1, os dois seguidores
  confirmam, o quórum de 2 é atingido e todos aplicam. `commit_index` e
  `applied_index` valem 1 em todos os nós.
- **Um nó fora:** com o nó 2 particionado, a escrita 2 ainda é confirmada pelo
  líder mais o nó 1. O nó 2 fica em `indice=1, applied=1`: ele nem recebeu a
  entrada.
- **Sincronização:** ao curar a partição, `sincronizar` envia a entrada
  faltante ao nó 2 e propaga o novo `commit_index`. O seguidor alcança o
  líder e aplica `b=2`.
- **Minoria:** com dois nós particionados, a escrita 3 é anexada ao log do
  líder (`indice=3`), mas não recebe confirmações suficientes. O
  `commit_index` continua em 2 e o estado não muda. A entrada fica pendente e
  pode ser confirmada quando a maioria voltar.
- **Recuperação da pendência:** depois de curar os dois nós, `sincronizar`
  percebe que a entrada 3 agora está na maioria, avança `commit_index` para 3
  e aplica `c=3` em todos os nós.
- **Termo:** todas as entradas foram criadas pelo mesmo líder no termo 1. Na
  próxima aula, o termo muda quando um novo líder é eleito, e entradas de
  termos antigos passam a exigir cuidado extra.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| confirmar uma escrita só no líder | queda do líder perde a operação | confirmar apenas com maioria (`W=2` em três nós) |
| aplicar no seguidor antes de saber o `commit_index` | estado diferente entre nós | aplicar somente até o commit propagado pelo líder |
| achar que `commit_index` e `applied_index` são iguais | snapshot ou leitura antecipada de estado ainda não aplicado | manter os dois contadores separados |
| ignorar a partição e continuar aceitando escritas | cliente recebe confirmação que pode desaparecer | devolver erro quando não houver quórum |
| não reenviar entradas a um seguidor atrasado | réplica fica permanentemente desatualizada | guardar `match_index`/pendências e reenviar na sincronização |
| sobrescrever o log no meio quando há conflito | entradas confirmadas podem ser perdidas | truncar apenas sufixo conflitante a partir de um ponto não confirmado |
| ordenar entradas só pelo relógio | dois nós discordam da ordem | usar índice e termo do log como fonte de ordem |

## Resumo

- Replicação de máquina de estados aplica a mesma sequência de comandos na
  mesma ordem em todos os nós.
- Cada entrada tem índice, termo e comando; `commit_index` marca o que a
  maioria confirmou e `applied_index` marca o que o estado local já aplicou.
- Um líder sem maioria não confirma; um seguidor atrasado recebe as entradas
  pendentes na sincronização.
- O líder fixo resolve o caminho da escrita, mas ainda não resolve quem é o
  líder quando ele cai. A próxima aula entra na eleição e nos termos:
  [Raft: termos, eleição e commit](./2-raft-eleicao-termos-commit.md).

<LessonComplete
    moduleId="rust-advanced-module-9"
    lessonId="1-replicacao-log-lider-seguidor"
/>
