---
sidebar_position: 2
sidebar_label: 2. Relógios, Lamport e HLC
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Relógios, Lamport e HLC

## Objetivo

- separar o que `Instant` garante do que `SystemTime` promete e reconhecer
  skew e saltos de relógio entre máquinas;
- usar relógio de Lamport para preservar a ordem causal e entender por que ele
  não identifica eventos concorrentes;
- implementar HLC (*Hybrid Logical Clock*) combinando tempo físico e contador
  lógico;
- escolher o timestamp certo para logs, ordem de eventos e leases.

## Dois relógios locais, nenhum relógio global

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de três relógios de parede com horários diferentes e de um contador lógico que cresce a cada mensagem, representando relógios físicos e lógicos."
    caption="Máquinas diferentes não compartilham um relógio; até relógios de parede sincronizados por NTP discordam e podem voltar atrás."
    size="small"
    align="right"
/>

Em um processo só, `Instant::now()` resolve duas perguntas: quanto tempo
passou e qual prazo ainda resta. Entre processos, `Instant` não serve para
comparar: sua origem é arbitrária em cada máquina e não tem relação com o
`Instant` de outro nó. `SystemTime` tenta representar o tempo "de parede"
(data e hora do mundo), mas depende de NTP, suspensão da máquina e ajuste
manual, e pode apresentar **skew** (diferença entre máquinas) ou até voltar
atrás durante um ajuste.

A tabela abaixo resume os quatro relógios; os dois primeiros são físicos e
locais, e os dois últimos são lógicos (ordenação entre eventos):

| Relógio | O que é | Use para | Não use para |
| --- | --- | --- | --- |
| `Instant` | relógio monotônico local, sem data nem base comum entre máquinas | medir intervalos, timeout, deadline e duração de lease | comparar com outra máquina ou persistir como data |
| `SystemTime` | relógio de parede, sujeito a NTP, suspensão e ajuste manual | timestamp de log/API e exibição para humanos | medir tempo decorrido ou ordem causal |
| Lamport | contador lógico incrementado por evento e por `max(local, remoto) + 1` ao receber | preservar causalidade e desempatar uma ordem total pelo id do nó | estimar tempo real entre eventos |
| HLC | par `(físico_ms, lógico)` que acompanha o relógio de parede sem retroceder | ordenar eventos com causalidade e timestamps próximos do tempo real | medir intervalos com precisão de nanossegundos |

A conclusão é que ordem e tempo são problemas diferentes. Para saber
**quanto tempo esperou**, use `Instant`. Para saber **se A causou B**, use um
relógio lógico ou um vetor de versões. Para carimbar **quando aconteceu**, use
parede com cuidado, reconhecendo que a data pode estar errada em milissegundos
ou mais.

## Lamport: causa e ordem total

Leslie Lamport definiu uma relação **happens-before** (`→`): eventos dentro
da mesma thread são ordenados; o envio de uma mensagem acontece antes do
recebimento dela; e a relação é transitiva. Eventos em ramos que não se
comunicam são **concorrentes**: não existe "antes" nem "depois" entre eles.

O relógio de Lamport é um contador inteiro `L` por processo com duas regras:

1. antes de cada evento local, `L += 1`;
2. ao enviar uma mensagem, envia o `L` atual; ao receber `L_msg`,
   faz `L = max(L, L_msg) + 1`.

Assim, se `a → b`, então `L(a) < L(b)`. A recíproca **não vale**: `L(a) <
L(b)` não prova que `a` causou `b`; dois eventos concorrentes podem receber
contadores diferentes (ou iguais) e ainda assim um não depende do outro. Para
obter uma ordem total, desempate por `(contador, id_do_nó)`, mas essa ordem
é uma escolha arbitrária, não uma causalidade.

## HLC: parecido com relógio de parede, mas não retrocede

O HLC (utilizado em bancos distribuídos como CockroachDB) combina o relógio
físico com um contador lógico: cada timestamp é um par `(fisico_ms, logico)`
comparado na ordem lexicográfica. A ideia é ficar perto do relógio de parede
para logs e operação, sem perder a garantia de que um evento que recebeu uma
mensagem terá timestamp maior que o evento de envio, mesmo que o relógio
físico local esteja atrasado.

As regras práticas:

- **evento local:** `fisico = max(fisico, agora)`; se o físico não avançou,
  incrementa `logico`; se avançou, zera `logico`;
- **recebimento:** `fisico = max(fisico_local, fisico_remoto, agora)`; se o
  físico empatou com os dois lados, `logico = max(logico_local,
  logico_remoto) + 1`; se só o local ficou igual, incrementa o local; se só o
  remoto ficou igual, usa `remoto.logico + 1`; se o físico avançou, zera.

O HLC tem duas propriedades úteis: **monotonicidade causal** (mensagem
recebida gera timestamp maior que a enviada) e **proximidade do relógio
físico** (quando o relógio de parede avança, o HLC acompanha). Se o relógio de
parede estiver muito adiantado em um nó, o HLC também fica adiantado; por
isso ainda é importante limitar o skew de NTP na operação.

```rust showLineNumbers
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Hlc {
    fisico_ms: u64,
    logico: u32,
}

impl Hlc {
    fn local(&mut self, agora_ms: u64) -> Self {
        let anterior = self.fisico_ms;
        self.fisico_ms = self.fisico_ms.max(agora_ms);
        if self.fisico_ms == anterior {
            self.logico += 1;
        } else {
            self.logico = 0;
        }
        *self
    }
}
```

## Exemplo executável

O exemplo mostra dois nós trocando mensagens com Lamport e HLC. O tempo
físico é simulado em milissegundos para a saída ser sempre a mesma:

<InteractiveCodeSnippet
    src="code/mod26/relogios.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
lamport: A1=1 A2=2 B1=1 mensagem=3(de=0) recebe_em_B=4
lamport concorrente: A1=1 B1=1; ordem total = (1, no=0) < (1, no=1)
hlc A local(1000)=Hlc { fisico_ms: 1000, logico: 1 }
hlc B local(900)=Hlc { fisico_ms: 900, logico: 1 }
hlc B recebe A -> Hlc { fisico_ms: 1000, logico: 2 }
hlc B local com parede atrasada(850) -> Hlc { fisico_ms: 1000, logico: 3 }
hlc A local(1000)=Hlc { fisico_ms: 1000, logico: 2 }
hlc A recebe B -> Hlc { fisico_ms: 1000, logico: 4 }
hlc monotono: true
```

O que observar:

- **Lamport:** `A1=1`, `A2=2`, `B1=1`. `A1` e `B1` são concorrentes; a ordem
  total só é decidida pelo id do nó. Depois de receber a mensagem de A (`L=3`),
  B calcula `max(1, 3) + 1 = 4`, preservando a causalidade.
- **HLC no mesmo relógio:** A e B começam com relógios de parede diferentes
  (`1000` e `900`). Quando B recebe um timestamp de A, seu físico sobe para
  `1000` e o lógico vira `2`; o timestamp de B fica maior que o de A, mesmo
  sem o relógio físico dele ter avançado.
- **Parede atrasando:** quando o relógio de parede de B cai para `850`, o HLC
  continua em `fisico_ms = 1000` e incrementa o lógico para `3`. Nenhum
  timestamp retrocede.
- **Recebimento em A:** A recebe `(1000, 3)` e gera `(1000, 4)`. A cadeia
  `ta <= tb_recebe <= tb_atrasado <= ta_recebe` é verdadeira; o contador
  lógico é o desempate quando o físico empata.

## Em que isso aparece no `armazem`

- **Logs e auditoria:** o timestamp do HLC serve para ordenar eventos entre
  nós e ainda ser legível perto do relógio de parede; para medir intervalo de
  uma operação local, `Instant` continua sendo a fonte.
- **Versões do armazenamento:** o `ArmazemQuorum` do laboratório usa uma
  versão inteira gerada pelo coordenador; em um sistema com escritores em
  vários nós, um HLC ou contador por chave cumpre papel parecido para decidir
  qual valor é mais novo.
- **Leases:** prazo de lease usa `Instant`/relógio monotônico e limite
  conhecido de drift; nunca `SystemTime` cru. A expiração do lease deve ser
  aceita com margem para skew; a Aula 4 aprofunda esse ponto.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `SystemTime` para timeout | NTP adianta/atrasa e o prazo fica errado | `Instant` para duração e deadline |
| comparar `Instant` de máquinas diferentes | números sem base comum | HLC/Lamport ou versão de protocolo |
| achar que Lamport identifica concorrência | `L(a) < L(b)` não prova causalidade | use vetor de versões quando precisar detectar concorrência |
| ordenar eventos só pelo relógio de parede | skew e NTP invertem a ordem causal | HLC ou relógio lógico no protocolo |
| usar relógio de parede para expirar lease | salto para trás estende lease; salto para frente expira cedo | relógio monotônico + margem de drift |
| ignorar NTP/skew na operação | HLC adiantado ou atrasado sem perceber | monitore offset e limite o skew dos nós |

## Resumo

- `Instant` é monotônico e local; `SystemTime` é parede e pode pular. Use o
  primeiro para duração e o segundo só para carimbo de data.
- Lamport preserva `→`, mas não distingue eventos concorrentes; a ordem total
  precisa de um desempate explícito.
- HLC é um par `(físico, lógico)` que não retrocede em mensagens e permanece
  próximo do relógio de parede.
- Em testes de sistemas distribuídos, use `RelogioManual` e passe `agora_ms`
  explicitamente para não depender de tempo real.

A ordem dos eventos ajuda a definir o que "consistente" significa. A próxima
aula compara linearizabilidade, consistência causal e eventual na prática:
[Consistência e CAP na prática](./3-consistencia-cap.md).

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="2-relogios-lamport-hlc"
/>
