---
sidebar_position: 3
sidebar_label: 3. Consistência e CAP
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Consistência, linearizabilidade e CAP na prática

## Objetivo

- definir linearizabilidade usando a história de operações e o tempo real;
- diferenciar consistência sequencial, causal e eventual, além de garantias
  de sessão como ler os próprios writes e leituras monotônicas;
- explicar o que são CAP e PACELC, o que significam suas letras e por que
  "escolha dois de três" é uma simplificação enganosa;
- reconhecer qual garantia cada desenho do `armazem` oferece.

## O que "consistente" significa

<LessonFigure
    name="match"
    alt="Ferris comparando duas histórias de operações em cartões, uma com leituras antigas e outra com leituras atualizadas, representando modelos de consistência."
    caption="Consistência é uma propriedade observável das histórias de operações, não uma característica vaga de um banco de dados."
    size="small"
    align="right"
/>

Consistência é uma afirmação sobre o que um cliente pode observar quando
várias operações acontecem em momentos diferentes e talvez em réplicas
diferentes. O modelo mais simples para estudar o assunto é um **registro de
um valor** (`Option<u32>`): cada operação é uma escrita (`escrever(v)`) ou uma
leitura (`ler() -> Option<u32>`). Cada operação tem um instante de início e um
instante de fim; o efeito de uma operação "acontece" em algum ponto entre os
dois.

```rust showLineNumbers
enum Operacao {
    Escrever { inicio: u64, fim: u64, valor: u32 },
    Ler { inicio: u64, fim: u64, retorno: Option<u32> },
}

// Regra do tempo real: se `a` terminou antes de `b` começar,
// então `a` precisa aparecer antes de `b` na ordem observada.
fn respeita_tempo_real(a: &Operacao, b: &Operacao) -> bool {
    !(b.fim() < a.inicio() && a.fim() < b.inicio())
}
```

Com essa base, os modelos ficam mais precisos:

| Modelo | Ordem | Respeita tempo real? | O que garante |
| --- | --- | --- | --- |
| linearizabilidade | total | sim | cada operação parece acontecer instantaneamente entre início e fim |
| consistência sequencial | total | não | todas as réplicas veem a mesma ordem, que pode discordar do tempo real |
| consistência causal | parcial (happens-before) | causal | efeitos de uma causa são vistos antes do efeito; concorrentes podem divergir |
| consistência eventual | não há | não | sem novas escritas, as réplicas convergem para o mesmo valor |
| read-your-writes (ler os próprios writes) | por cliente (sessão) | - | um cliente vê suas próprias escritas depois que elas retornam |
| leituras monotônicas | por cliente (sessão) | - | um cliente nunca vê um valor mais antigo do que já viu |

**Linearizabilidade** é a garantia mais forte e a mais fácil de testar para um
registro único: existe uma ordem total das operações que respeita o tempo real
e em que cada leitura devolve o valor da última escrita que a precede. Se uma
escrita terminou em `t=2` e uma leitura começou em `t=6` e devolveu o valor
anterior, a história não é linearizável: não importa qual réplica respondeu.

**Consistência causal** é mais fraca e mais barata: se uma operação `A`
aconteceu antes de `B` na relação happens-before (por exemplo, o mesmo cliente
fez `A`, recebeu a resposta e depois fez `B`), nenhuma réplica pode mostrar o
efeito de `B` sem o efeito de `A`. Escritas concorrentes podem ser aplicadas
em ordens diferentes em réplicas diferentes; quando as réplicas param de
receber escritas novas, **consistência eventual** diz que elas convergem para
o mesmo valor, mas "eventualmente" não dá prazo nem garante o valor durante
a janela instável.

## CAP e PACELC: o que são

**CAP** vem de **C**onsistency (consistência), **A**vailability
(disponibilidade) e **P**artition tolerance (tolerância a partição). É um
teorema formulado por Eric Brewer e formalizado por Seth Gilbert e Nancy Lynch:
quando ocorre uma **partição de rede**, um sistema distribuído não consegue
garantir ao mesmo tempo consistência linearizável e disponibilidade para todos
os clientes. As três propriedades, no contexto do teorema, são:

- **C (consistência, linearizável):** toda leitura enxerga a escrita mais
  recente confirmada (ou a operação falha, em vez de devolver dado antigo).
  Não é o "C" de ACID nem qualquer consistência: aqui é linearizabilidade.
- **A (disponibilidade):** todo nó que não falhou responde a toda requisição
  em tempo finito, mesmo que o valor esteja desatualizado.
- **P (tolerância a partição):** o sistema continua operando apesar de
  mensagens entre grupos de nós serem atrasadas ou perdidas. Em redes reais,
  partições acontecem; um sistema que não as tolera simplesmente para de
  responder quando elas ocorrem.

Por isso "escolha dois de três" é um slogan enganoso: a partição não é uma
escolha, é uma condição que pode acontecer. O que se escolhe é o comportamento
**durante** a partição: um sistema **CP** prefere recusar operações que não
alcançam quórum a servir dado antigo; um sistema **AP** continua respondendo em
ambos os lados com estado local e converge depois que a rede se recupera. Em
rede saudável, sem partição, o sistema pode oferecer consistência e
disponibilidade ao mesmo tempo.

```mermaid
flowchart TD
    accTitle: Decisao durante uma particao de rede
    accDescr: Quando a rede se divide, um sistema CP recusa operacoes que nao conseguem atingir o quorum para nao servir dado antigo. Um sistema AP continua atendendo nos dois lados e converge depois que a rede volta. Quando nao ha particao, o PACELC lembra que ainda existe troca entre latencia e consistencia.
    P["Rede particionada?"] -->|"sim | escolha principal"| CAP{"Precisa responder em ambos os lados?"}
    CAP -->|"não | CP"| CP["Recusa escrita/leitura sem quorum<br/>pode indisponibilizar minoria"]
    CAP -->|"sim | AP"| AP["Responde com estado local<br/>replica depois e converge"]
    P -->|"não | PACELC"| L["Sem particao: latencia x consistencia"]
```

**PACELC** (proposto por Daniel Abadi) amplia a pergunta para o tempo todo:

- **P:** se houver **P**artição, escolha entre **A**vailability e
  **C**onsistency: é o CAP.
- **E:** **E**lse (caso contrário, sem partição), escolha entre **L**atency e
  **C**onsistency.

A expansão completa é **P**artition: **A**vailability or **C**onsistency;
**E**lse: **L**atency or **C**onsistency. Exemplos:

| Perfil | Em partição | Sem partição | Exemplo |
| --- | --- | --- | --- |
| PC/EC | prioriza consistência (CP) | prioriza consistência | quórum em toda leitura e escrita, como o `ArmazemQuorum` |
| PA/EL | prioriza disponibilidade (AP) | prioriza baixa latência | réplica local que responde e sincroniza depois |
| PA/EC | prioriza disponibilidade | prioriza consistência | leitura local em partição, coordenada quando a rede está sã |

Coordenar quórum em todas as leituras custa uma ida e volta a mais a cada
operação; é o componente de latência do PACELC. No `armazem`, o
`ArmazemQuorum` do laboratório é **PC/EC** (exige quórum de escrita e de
leitura); um cache local ou uma réplica que responde sem quórum seria **PA/EL**
com convergência posterior.

## Exemplo executável

O exemplo implementa um verificador de linearizabilidade para histórias
pequenas (busca todas as ordens compatíveis com o tempo real) e mostra duas
réplicas que divergem e convergem com escrita por versão:

<InteractiveCodeSnippet
    src="code/mod26/consistencia.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
historia linearizavel: true
leitura apos escrita concluida (stale) e linearizavel: false
leitura correta e linearizavel: true
antes do merge: r1=Some(20) r2=Some(10)
depois do merge: r1=Some(20) r2=Some(20) convergiu=true
```

O que observar:

- **Ordem e tempo real:** a primeira história é linearizável porque a leitura
  pode ser colocada depois da escrita e devolve o valor `1`. A segunda não é:
  a escrita de `2` terminou em `t=5` e a leitura começou em `t=6`, então a
  leitura obrigatoriamente deveria ver `2`, mas devolveu `1`.
- **A leitura correta:** trocar o retorno para `Some(2)` torna a história
  linearizável. O valor não precisa ser "o mais novo do mundo", precisa ser
  consistente com alguma ordem que respeite o tempo real.
- **Réplicas eventuais:** `r1` recebeu `(2, 20)` e `r2` recebeu `(1, 10)` em
  ordens diferentes. As duas ainda divergem. Ao trocar estados e aplicar o
  merge por maior versão, ambas ficam com `20`. A convergência só acontece
  quando a troca de mensagens termina; durante a partição, clientes podem ver
  valores diferentes.
- **Por que isso importa:** o verificador é pequeno, mas o conceito é o mesmo
  usado por ferramentas como Jepsen: registrar início, fim, operação e
  retorno, e procurar uma ordem válida. Se nenhuma existe, o sistema não
  oferece aquela garantia.

## Qual garantia o `armazem` oferece

- **Um nó com `Mutex` e WAL:** linearizável no processo; depois de confirmar
  uma escrita com `fsync`, a leitura vê o valor.
- **`ArmazemQuorum` (Módulo 08):** CP no registro: `W=2, R=2` em três nós
  garante interseção entre o conjunto de escrita e o de leitura. Se a rede
  particiona e sobra minoria, ele prefere devolver erro a servir dado velho.
- **Réplicas sem quórum:** podem ser AP; aceitam leitura/escrita local e
  precisam de um mecanismo de merge (versão/HLC) e de um período de
  convergência. O cliente precisa saber que pode ver dados antigos.
- **Cache do Módulo 09 do intermediário:** é outra cópia eventual; TTL e
  invalidação delimitam a janela de inconsistência.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| chamar qualquer sistema de "consistente" | expectativa errada de leitura após escrita | nomear o modelo: linearizável, causal, eventual |
| achar que CAP se aplica o tempo todo | decisão errada em operação normal | CAP vale durante partição; sem partição, avalie latência (PACELC) |
| quórum de leitura e escrita sem interseção | leitura pode não ver a última escrita | escolha `W + R > N` e valide com testes |
| comparar versões por relógio de parede | skew escolhe valor errado no merge | versão lógica/HLC/counter monotônico |
| usar `sleep` para "esperar convergir" | teste instável e sem garantia | injete mensagens e verifique a convergência explicitamente |
| supor que consistência eventual é linearizável | cliente lê valor antigo e acha bug | documente a garantia e ofereça `read-your-writes` se necessário |

## Resumo

- A história de operações define o modelo: linearizabilidade exige uma ordem
  total compatível com o tempo real; causal preserva causas; eventual só
  promete convergência.
- CAP vale durante uma partição: CP recusa para não servir dado antigo; AP
  responde localmente e converge depois. PACELC lembra do custo de latência
  mesmo sem partição.
- Quórum com `W + R > N` fornece interseção para leituras enxergarem a última
  escrita confirmada; sem consenso, escritores concorrentes ainda precisam de
  regra de conflito.
- Testes de consistência registram histórias e procuram uma ordem válida em
  vez de confiar em "quase sempre passa".

Agora que você sabe o que quer garantir, a próxima aula constrói o mecanismo:
[Quórum, leases e fencing tokens](./4-quorum-leases-fencing.md).

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="3-consistencia-cap"
/>
