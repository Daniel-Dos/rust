---
sidebar_position: 4
sidebar_label: 4. Quórum, leases e fencing
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Quórum, leases e fencing tokens

## Objetivo

- explicar por que `W + R > N` faz escrita e leitura se encontrarem em pelo
  menos um nó;
- implementar escrita e leitura por quórum com versão e idempotência;
- usar leases com expiração e renovação sem depender de relógio de parede;
- entender por que lease sozinho não impede um líder antigo de escrever e
  como fencing tokens resolvem esse problema no armazenamento.

## Quórum: maioria para escrever, maioria para ler

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo entre três nós de armazenamento e uma chave de fencing com número crescente, representando proteção contra líderes atrasados."
    caption="Quórum garante interseção; fencing garante que o efeito de um líder antigo não sobrescreva o novo."
    size="small"
    align="right"
/>

Em um cluster de `N` nós, uma escrita é confirmada quando pelo menos `W` nós
aplicam a operação e respondem `OK`. Uma leitura consulta `R` nós e escolhe o
valor de maior versão entre as respostas. Se `W + R > N`, todo conjunto de
escrita e todo conjunto de leitura necessariamente compartilham pelo menos um
nó: esse nó tem a versão mais recente confirmada, e a leitura não pode
terminar com um valor mais antigo. Para `N = 3`:

| Configuração | Tolerância a falha (escrita/leitura) | Escrita | Leitura | Uso típico |
| --- | --- | --- | --- | --- |
| `W=2, R=2` | 1 / 1 nó | espera 2 acks | consulta 2 nós | equilíbrio didático do lab |
| `W=3, R=1` | 0 / 2 nós | lenta e frágil | rápida | evitar; escrita não tolera falha |
| `W=1, R=3` | 2 / 0 nós | rápida | lenta | evitar; leitura não tolera falha |
| `W=2, R=1` | 1 / 2 nós | 2 acks | 1 nó | `W+R=3` não é maior que `N`: pode ler antigo |

`W + R > N` é necessário para a interseção, mas não é **consenso**. Dois
clientes podem escrever na mesma chave ao mesmo tempo e gerar versões
concorrentes; o vencedor depende de quem consegue confirmar, e um nó pode ter
a versão maior sem que o outro saiba. O Módulo 09 tratará de log replicado,
líder e consenso (Raft); aqui o quórum resolve persistência e leitura
majoritária em um cluster simples.

## Leases: permissão com prazo de validade

Um **lease** é uma permissão temporária: "você é o líder até `t = 100`". Ele
permite coordenar sem perguntar a todos a cada operação. O emissor gera o
lease com duração e o dono precisa renovar antes do vencimento. Regras
práticas:

- o dono deve parar de agir **antes** do prazo (margem para latência e
  processamento);
- quem concede só pode entregar novo lease **depois** do prazo do anterior
  mais uma margem para skew de relógio (o exemplo didático usa margem zero e
  `agora < expira`; em produção, dimensione a margem);
- prazos de lease usam relógio monotônico local e duração conhecida, nunca
  `SystemTime` sujeito a ajuste;
- renovar mantém o mesmo token; conceder para outro dono gera token novo.

O lease sozinho tem um furo clássico: um processo pode ficar pausado por um
GC longo, uma pausa de VM ou uma partição de rede. Ele acorda depois do prazo,
"acha" que ainda é líder e envia uma escrita atrasada para o armazenamento.
Se o novo líder já assumiu, os dois podem escrever ao mesmo tempo. O lease
limita a janela em que isso deveria acontecer, mas não impede o processo
atrasado de enviar bytes.

## Fencing token: o armazenamento fecha a porta

O fencing token resolve o furo colocando um número monotônico em cada lease.
Cada vez que o emissor concede um lease (para qualquer líder), ele incrementa
o token: `1`, `2`, `3`, .... Toda escrita carrega o token do líder. O
armazenamento guarda, por chave, o maior token já visto e **rejeita** escritas
com token menor:

```rust showLineNumbers
let atual = ultimo_token.get(chave).copied().unwrap_or(0);
if token < atual {
    return Err(ErroEscrita::TokenObsoleto {
        recebido: token,
        atual,
    });
}
// token >= atual: aceita a escrita e guarda o maior token
```

O ponto crucial é **onde** a checagem acontece: no recurso compartilhado, não
no cliente. Se o líder antigo simplesmente "prometer que parou", um pause ou
bug pode quebrar a promessa. Se o armazenamento rejeita token obsoleto, nem
um cliente mal-comportado consegue sobrescrever a geração atual. O token pode
ser aceito igual ao último para permitir que o líder atual faça várias
escritas; o que não pode é um token **menor** avançar.

```mermaid
sequenceDiagram
    accTitle: Líder antigo rejeitado pelo fencing token
    accDescr: O líder 1 recebe token 1 e escreve. Seu lease expira e o líder 2 recebe token 2 e escreve. Quando a mensagem atrasada do líder 1 chega com token 1, o armazenamento compara com o último token 2 e rejeita a escrita.
    participant L1 as Líder 1
    participant S as Armazenamento
    participant E as Emissor de leases
    participant L2 as Líder 2
    E->>L1: lease token=1 até t=100
    L1->>S: PUT sku-1 = v1 (token 1)
    Note over L1: pausa longa; lease expira
    E->>L2: lease token=2
    L2->>S: PUT sku-1 = v2 (token 2)
    L1->>S: PUT sku-1 = antigo (token 1)
    S-->>L1: TokenObsoleto { recebido: 1, atual: 2 }
```

## Exemplo executável

O exemplo mostra um cluster de três nós com quórum `W=2, R=2`, um emissor de
leases com expiração/renovação e um armazenamento com fencing por chave:

<InteractiveCodeSnippet
    src="code/mod26/quorum_lease.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
quorum escrita: versao=1 leitura=Some((1, "abc"))
com um nó fora: versao=2 acks_esperados=2
com dois nós fora: escrita=Err(ErroQuorum)
lease lider1: Lease { dono: "lider-1", token: 1, expira_ms: 100 }
escrita lider1: versao=3
lease lider2: Lease { dono: "lider-2", token: 2, expira_ms: 201 }
escrita lider2: versao=4
escrita atrasada do lider1: Err(TokenObsoleto { recebido: 1, atual: 2 })
valor final: Some((4, "valor-lider2"))
renovar lease antigo: Err(TokenDesconhecido)
renovar lease expirado: Err(LeaseExpirada)
```

O que observar:

- **Interseção:** com um nó fora, a escrita ainda recebe dois acks e a leitura
  consulta dois nós. A versão sobe para `2`; com dois nós fora, a escrita não
  atinge o quórum e devolve `ErroQuorum`.
- **Versão global:** o cluster incrementa a versão a cada escrita confirmada
  (`1`, `2`, `3`, `4`); a leitura escolhe a maior versão entre as respostas.
  Neste exemplo as versões são por cluster; em produção você pode usar versão
  por chave ou HLC.
- **Lease expirando:** `lider-1` recebe token `1` com prazo `100`. Em `t=101`
  o lease já não vale e `lider-2` recebe token `2` com prazo `201`. Não existe
  dois líderes válidos ao mesmo tempo no emissor.
- **Fencing:** `lider-1` estava pausado e só depois tenta escrever com token
  `1`. O armazenamento já viu token `2` e recusa com `TokenObsoleto`; o valor
  final continua sendo o do líder novo.
- **Renovação:** o token antigo não é aceito para renovar (`TokenDesconhecido`)
  e o lease novo expirado também não renova (`LeaseExpirada`). Renovar não
  cria token novo; conceder para outro líder cria.

## Onde isso entra no `armazem`

As primitivas desta aula não ficam isoladas. No Módulo 09, o crate
`armazem-cluster` depende de `armazem-dist`:

- usa `QUORUM_ESCRITA` como base de quórum do consenso por nó;
- usa `RedeSimulada` nos testes para entregar, atrasar, particionar e duplicar
  mensagens `RequestVote` e `AppendEntries`;
- o `ClusterRuntime`, no `armazem-service`, usa `EmissorLease` no líder real e
  valida o fencing token antes de propor uma escrita.

O mesmo `QUORUM_ESCRITA` que aparece no laboratório vira a regra de maioria do
Raft, e o fencing token que rejeita `lider-1` no exemplo protege o serviço
quando um líder antigo fica isolado e volta depois de uma pausa.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| `W + R <= N` | leitura pode não enxergar a última escrita | use `W + R > N` e teste com partição |
| confundir quórum com consenso | dois escritores concorrentes divergem | log/líder/termo no Módulo 09 |
| validar token de fencing no cliente | cliente antigo ignora a checagem e sobrescreve | checar e persistir o maior token no armazenamento |
| reiniciar o contador de token | novo líder reutiliza token antigo | token persistido/monotônico no emissor |
| usar lease sem margem de relógio | dois líderes válidos durante skew | margem para drift + fencing no recurso |
| renovar lease expirado | dono acha que continua líder | rejeitar renovação após expiração e exigir novo lease/token |
| guardar token só em memória do processo | reinício perde o maior token | persistir no mesmo local da escrita (ou no log) |

## Resumo

- Quórum exige `W + R > N`: escrita confirmada em pelo menos `W` nós e leitura
  de `R` nós garante interseção. `N=3, W=2, R=2` tolera um nó fora.
- Lease é permissão temporária; use prazo monotônico, renovação e margem para
  skew, e pare antes de expirar.
- Lease não impede um líder atrasado de enviar escrita: fencing token
  monotônico validado pelo armazenamento garante que só a geração mais nova
  avance.
- No laboratório, o emissor de lease e o `ArmazemFencing` ficam em
  `armazem-dist`, testados com a mesma `RedeSimulada`.

A última aula junta tudo em testes reproduzíveis:
[Injeção de falhas e testes determinísticos](./5-injecao-falhas-testes.md).

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="4-quorum-leases-fencing"
/>
