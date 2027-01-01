---
sidebar_position: 0
sidebar_label: Sistemas distribuídos I
pagination_label: 'Trilha avançada: Módulo 08'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Sistemas distribuídos I: falhas, tempo e consistência

Até aqui o `armazem` viveu em um processo só: o runtime, o protocolo binário,
o WAL e o índice foram endurecidos para um nó confiável. Neste módulo a
pergunta muda: **o que acontece quando existe mais de um nó, a rede atrasa ou
parte, o relógio de cada máquina discorda e uma operação pode ser repetida?**

O fio condutor é a construção de um cluster simulado e determinístico. Em vez
de esconder as falhas atrás de `sleep` e de sorte, você vai controlar tempo,
entrega, partição, descarte, duplicação e expiração de leases. Assim cada
invariante (quórum, idempotência, fencing) pode ser testada e reproduzida.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com três nós, um relógio, uma rede particionada e um token de fencing, representando um cluster simulado."
    caption="Em sistemas distribuídos, falha e tempo fazem parte do contrato, não são detalhes de infraestrutura."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod26`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26). O workspace Cargo completo do laboratório fica em [`static/code/mod26/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26/projeto) e também no repositório [`lets-rust-codigo/avancado/mod26`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod26).

## O que é um sistema distribuído?

Um **sistema distribuído** é um conjunto de processos (os **nós**) que rodam
em máquinas diferentes, cooperam trocando mensagens por uma rede e **não
compartilham memória nem um relógio global confiável**. Cada nó tem seu próprio
estado, pode parar ou reiniciar de forma independente, e a rede pode atrasar,
reordenar, duplicar ou descartar mensagens.

Isso muda as perguntas de projeto em relação a um programa de um processo só:

- **Ownership local não basta:** um `Mutex` protege dados dentro de um nó, mas
  não impede outro nó de escrever no mesmo dado ao mesmo tempo; é preciso um
  protocolo entre nós.
- **Não existe "agora" compartilhado:** cada máquina lê o próprio relógio;
  timeouts viram suspeitas e a ordem de eventos precisa de relógios lógicos ou
  versões.
- **Falha é parcial:** um nó pode cair, a rede pode dividir o cluster em
  grupos que não se enxergam, e o cliente não sabe distinguir lentidão de
  morte.
- **Operações podem ser repetidas:** uma resposta perdida faz o cliente tentar
  de novo; sem idempotência, o efeito pode acontecer duas vezes.
- **Coordenação tem custo:** decidir quem pode escrever, por quanto tempo e em
  nome de qual geração exige quórum, leases e fencing tokens.

O `armazem` dos módulos anteriores roda em um único nó. Neste módulo ele passa
a ser modelado como um cluster de três nós em uma rede simulada, sem
abandonar o servidor real, para que você possa controlar e testar essas
falhas de forma reproduzível. As primitivas criadas aqui em `armazem-dist`
serão consumidas pelo `armazem-cluster` e pelo `armazem-service` no Módulo 09.

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- classificar falhas de nó e de rede e usar timeouts, deadlines e retry
  idempotente com backoff e jitter sem criar tempestades de requisições;
- implementar um circuit breaker com estados fechado, aberto e meio aberto e
  explicar quando ele protege o sistema e quando só esconde o problema;
- diferenciar relógios monotônicos de relógio de parede e usar Lamport e HLC
  para ordenar eventos entre nós;
- explicar linearizabilidade, consistência causal, eventual, CAP e PACELC na
  prática, reconhecendo qual garantia cada desenho oferece;
- coordenar um cluster simulado com quórum de escrita/leitura, leases com
  expiração e fencing tokens que rejeitam líderes antigos;
- montar testes determinísticos com relógio manual, rede simulada e injeção
  de falhas, reproduzindo o mesmo cenário em toda execução.

## Aulas

1. [Falhas, timeout, retry e disjuntor](./1-falhas-timeout-retry.md): modelos
   de falha, deadlines, idempotência, backoff com jitter e circuit breaker.
2. [Relógios, Lamport e HLC](./2-relogios-lamport-hlc.md): monotônico versus
   parede, ordem causal, timestamps lógicos e híbridos.
3. [Consistência e CAP na prática](./3-consistencia-cap.md): linearizabilidade,
   consistência causal, eventual, réplicas divergentes e convergência.
4. [Quórum, leases e fencing](./4-quorum-leases-fencing.md): interseção de
   quóruns, expiração de leases e tokens monotônicos no armazenamento.
5. [Injeção de falhas e testes](./5-injecao-falhas-testes.md): simulação
   determinística, relógio manual, rede com falhas e invariantes.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas:
   transporte simulado, quórum, leases/fencing e cenário de falhas.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 07 com `armazem-fast` e um WAL otimizado em um nó.
No Módulo 08 ele ganha a crate **`armazem-dist`**, uma biblioteca de coordenação
e simulação:

- **`relogio`**: `RelogioManual`, `Lamport` e `Hlc`;
- **`rede`**: `RedeSimulada`, `Envelope` e `InjetorFalhas` com partição,
  atraso, descarte e duplicação;
- **`quorum`**: `ArmazemQuorum` com versões, quórum 2/3 e idempotência por
  requisição;
- **`lease`**: `EmissorLease`, `Lease` e `ArmazemFencing` com tokens
  monotônicos por chave.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 08
    accDescr: A rede simulada entrega mensagens entre cliente e tres nos com atraso, particao, descarte e duplicacao. O quorum exige dois acks para escrita e duas respostas para leitura. O emissor de lease gera tokens crescentes que o fencing valida antes de escrever no quorum.
    CLI["Cliente simulado"] --> REDE["RedeSimulada<br/>atraso + particao + falhas"]
    REDE --> N0["No 0<br/>versao + valor"]
    REDE --> N1["No 1<br/>versao + valor"]
    REDE --> N2["No 2<br/>versao + valor"]
    N0 --> QUORUM["ArmazemQuorum<br/>W=2, R=2"]
    N1 --> QUORUM
    N2 --> QUORUM
    LEASE["EmissorLease<br/>token monotônico"] --> FENCE["ArmazemFencing<br/>rejeita token antigo"]
    FENCE --> QUORUM
    RELOGIO["RelogioManual"] --> REDE
    RELOGIO --> LEASE
```

A regra que atravessa o módulo: **não confie em relógio de parede, em entrega
garantida nem em "provavelmente ainda sou o líder"**. Cada garantia precisa
estar no protocolo e ser testada com a falha correspondente.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas cumulativas:
transporte e relógio simulados, quórum de escrita/leitura, leases com fencing
e injeção de falhas com cenário completo. As soluções isoladas ficam em
`static/code/mod26/lab/` e o workspace completo em
[`static/code/mod26/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26/projeto).

## Fontes usadas

As aulas conferiram comportamento e ideias em:

- [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html)
  e [`std::time::SystemTime`](https://doc.rust-lang.org/std/time/struct.SystemTime.html):
  relógio monotônico local e relógio de parede sujeito a ajustes;
- [Leslie Lamport, *Time, Clocks, and the Ordering of Events in a Distributed
  System*](https://lamport.azurewebsites.net/pubs/time-clocks.pdf): ordem
  parcial, relógio lógico e ordem total por desempate;
- [Kulkarni et al., *Logical Physical Clocks and Consistent Snapshots in
  Globally Distributed Databases*](https://cse.buffalo.edu/tech-reports/2014-04.pdf):
  algoritmo HLC;
- [Martin Kleppmann, *How to do distributed locking*](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html):
  limites de leases e necessidade de fencing tokens;
- [Jepsen](https://jepsen.io/): história, linearizabilidade e análise de
  sistemas distribuídos;
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) e
  documentação de `std`: edition 2024 e APIs usadas nos exemplos.
