---
sidebar_position: 0
sidebar_label: Sistemas distribuídos II
pagination_label: 'Trilha avançada: Módulo 09'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Sistemas distribuídos II: replicação, consenso e rebalanceamento

No Módulo 08 você aprendeu a lidar com falhas de rede, relógios, quórum,
leases e fencing em um cluster simulado. Agora o `armazem` precisa ir além de
guardar três cópias do mesmo valor: ele precisa **replicar um histórico
ordenado de operações**, escolher um líder sem dois líderes no mesmo termo,
recuperar nós atrasados por snapshot e redistribuir chaves quando um membro
entra ou sai.

Este módulo constrói o crate `armazem-cluster` com log replicado, Raft
didático (termos, eleição, log matching e commit), snapshot com compactação e
consistent hashing com nós virtuais. O objetivo não é substituir uma
biblioteca de consenso pronta em produção, mas entender cada peça e saber
testar as invariantes que ela precisa cumprir.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com três nós replicando um log, um líder eleito por termo e um anel de consistent hashing com nós virtuais."
    caption="Replicação copia dados; consenso garante que todos apliquem o mesmo histórico na mesma ordem."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod27`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27). O workspace Cargo completo do laboratório fica em [`static/code/mod27/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27/projeto) e também no repositório [`lets-rust-codigo/avancado/mod27`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod27).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar replicação de máquina de estados, diferença entre `commit_index` e
  `applied_index` e como um seguidor atrasado se recupera;
- implementar eleição por termos no estilo Raft, com voto condicionado ao log
  atualizado e commit por maioria;
- explicar as propriedades de segurança do Raft e reconhecer um candidato
  desatualizado ou um líder antigo tentando agir;
- criar snapshots com checksum, compactar o log e recuperar um nó a partir de
  snapshot mais sufixo;
- usar consistent hashing com nós virtuais, calcular plano de migração e
  explicar por que adicionar um nó move pouca coisa;
- montar testes determinísticos de consenso, partição e rebalanceamento,
  distinguindo simulação, teste de loopback e verificação de invariantes.

## Aulas

1. [Replicação líder-seguidor e log indexado](./1-replicacao-log-lider-seguidor.md):
   estado replicado, entradas, commit, `applied_index` e partição.
2. [Raft: termos, eleição e commit](./2-raft-eleicao-termos-commit.md):
   papéis, termos, voto com log atualizado, replicação e segurança.
3. [Snapshot, recuperação e compactação](./3-snapshot-recovery-compactacao.md):
   snapshot com checksum, compactação, instalação e seguidor atrasado.
4. [Consistent hashing e rebalanceamento](./4-consistent-hashing-rebalanceamento.md):
   anel, nós virtuais, migração mínima e operação de membros.
5. [Operação de membros, cluster em localhost e testes](./5-operacao-membros-testes-seguranca.md):
   mudança de configuração, loopback, injeção de falhas e invariantes.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas:
   log replicado, eleição, snapshot e rebalanceamento.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 08 com `armazem-dist`: relógio manual, rede
simulada, quórum, lease e fencing. No Módulo 09 ele ganha a crate
**`armazem-cluster`** e a camada **`armazem-service`**, que conecta o cluster
ao servidor em processos separados:

- **`log`**: `Comando`, `Entrada`, `Log`, `commit_index` e `applied_index`.
- **`raft`**: `NoRaft` e `ClusterRaft` com termos, eleição, log matching,
  commit por maioria e partição de nós.
- **`snapshot`**: `Snapshot` com checksum, compactação, recuperação e
  instalação em seguidor atrasado.
- **`anel`**: `Anel` com consistent hashing, nós virtuais e plano de
  migração.
- **`distribuido`**: `NoDistribuido`, mensagens `MensagemRaft` e
  serialização binária para consenso por nó.
- **`armazem-service`**: `ClusterRuntime` com RPC TCP, diário WAL, snapshot,
  lease/fencing de `armazem-dist` e `ArmazemReplicado`; o servidor sobe em
  modo cluster com `--cluster-id`, `--cluster-peer` e `--cluster-membros`.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 09
    accDescr: O cliente envia comandos ao lider. O lider anexa entradas com indice e termo ao log, replica para os seguidores, confirma com maioria e aplica ate commit_index. Um snapshot compacta entradas antigas e ajuda um seguidor atrasado. O anel de consistent hashing decide qual no possui cada chave.
    CLI["Cliente"] --> SERVICE["armazem-service<br/>ClusterRuntime + TCP"]
    SERVICE --> LIDER["Lider<br/>anexa indice + termo"]
    SERVICE --> SEG1["Seguidor 1<br/>log + estado"]
    SERVICE --> SEG2["Seguidor 2<br/>log + estado"]
    LIDER --> SEG1["Seguidor 1<br/>log + estado"]
    LIDER --> SEG2["Seguidor 2<br/>log + estado"]
    LIDER -->|"maioria confirma"| COMMIT["commit_index"]
    COMMIT --> APPLY["aplica ate applied_index"]
    APPLY --> SNAP["snapshot + compactacao"]
    SNAP --> NOVO["seguidor atrasado<br/>snapshot + sufixo"]
    CHAVES["chaves"] --> ANEL["anel com vnodes"]
    ANEL --> DONO["no responsavel"]
```

A regra que atravessa o módulo: **o histórico é a verdade**. O estado em
memória é apenas o resultado de aplicar a mesma sequência de comandos na mesma
ordem em todos os nós.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas
cumulativas: log replicado com commit por maioria, Raft com eleição e termos,
snapshot com compactação/recuperação e consistent hashing com rebalanceamento.
As soluções isoladas ficam em `static/code/mod27/lab/` e o workspace completo
em
[`static/code/mod27/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27/projeto).

## Fontes usadas

As aulas conferiram conceitos, algoritmos e APIs em:

- [Diego Ongaro e John Ousterhout, *In Search of an Understandable Consensus
  Algorithm* (Raft)](https://raft.github.io/raft.pdf) e
  [raft.github.io](https://raft.github.io/): líder, termos, eleição, log
  matching, commit e regras de segurança;
- [Consistent hashing (Wikipedia)](https://en.wikipedia.org/wiki/Consistent_hashing)
  e [Amazon Dynamo paper](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf):
  anel de hash, nós virtuais e rebalanceamento mínimo, com base no trabalho de
  Karger et al.;
- [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
  e [`std::net::TcpListener`](https://doc.rust-lang.org/std/net/struct.TcpListener.html):
  estruturas ordenadas e base para um harness de `localhost`;
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) e
  documentação de `std`: edition 2024 e APIs usadas nos exemplos.
