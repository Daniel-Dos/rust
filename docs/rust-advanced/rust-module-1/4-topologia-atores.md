---
sidebar_position: 4
sidebar_label: 4. Topologia e atores
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Topologia: monólito modular, atores e supervisão

## Objetivo

- comparar monólito modular, ator com estado próprio e separação em processos;
- modelar comandos como enum que move dados e devolve respostas por canal;
- perceber o custo de um canal limitado e onde a backpressure precisa existir;
- explicar o que é supervisão e como tratar falha de um ator sem derrubar o
  sistema inteiro;
- decidir a topologia inicial do `armazem` sem superengenharia.

<LessonFigure
    name="quadro-negro"
    alt="Ferris desenhando em um quadro-negro uma topologia de caixas e setas com um único ator dono do estado."
    caption="Topologia é decisão sobre quem pode falhar sozinho e quem precisa compartilhar estado."
    size="small"
    align="right"
/>

O `armazem` do Módulo 01 é pequeno: um domínio, uma porta, um adapter em
memória e uma CLI. Com um ou poucos clientes, um handle com `Mutex` é simples
e correto. Mas quando vários produtores escrevem e um consumidor lê, o modelo de
estado compartilhado pede sincronização em cada operação; o modelo de ator
concentra a mutação em um único dono e faz a comunicação por mensagens.

Nenhum dos dois é sempre melhor. A pergunta é: **qual é a unidade de
concorrência e qual é a unidade de falha?**

## Três topologias para o mesmo armazém

As três opções abaixo diferem em quem é dono do estado, como serializam
operações e qual falha conseguem isolar:

| Topologia | Estado | Concorrência | Falha | Adequada quando |
| --- | --- | --- | --- | --- |
| monólito modular | um processo, portas e camadas | lock ou sharding dentro do processo | um panic pode derrubar o processo se não houver `catch_unwind` | início do sistema, equipe pequena, deploy único |
| ator(es) no processo | cada ator é dono do seu estado | mensagens em canais; um ator processa uma por vez | falha do ator pode ser supervisionada e o ator reiniciado | estado mutável com múltiplos produtores e regras serializadas |
| processos/serviços | estado particionado entre nós | RPC/rede, consenso, replicação | falha de nó isolada, exige consenso e operação | escala horizontal, tolerância a falha, múltiplas máquinas |

O `armazem` começa como **monólito modular**. O Módulo 02 adicionará sharding
dentro do processo; os módulos de sistemas distribuídos trazem réplicas e
consenso. O padrão de ator entra quando a serialização de comandos resolver um
problema real (ordem de escrita, fila de recuperação, coordenação de snapshot)
e não apenas porque “ator é elegante”.

```mermaid
flowchart LR
    accTitle: Topologia de atores do armazem
    accDescr: A CLI envia Comando pelo canal limitado para o ator Armazem; o ator é dono do BTreeMap, processa um comando por vez e responde por um canal de resposta dedicado.
    CLI["armazem-cli<br/>produtor"] -->|"Comando (move)"| Q["canal limitado<br/>capacidade 4"]
    Q --> ATOR["ator Armazem<br/>dono do BTreeMap"]
    ATOR -->|"resposta (canal 1)"| CLI
    ATOR --> DADOS[("estado privado")]
```

## Comandos que movem dados

O contrato de um ator costuma ser um enum de comandos. Cada comando carrega os
dados necessários e um canal de resposta quando o chamador precisa de retorno:

```rust showLineNumbers
#[derive(Debug)]
enum Comando {
    Inserir {
        chave: String,
        valor: Vec<u8>,
        resposta: SyncSender<Result<(), String>>,
    },
    Obter {
        chave: String,
        resposta: SyncSender<Option<Vec<u8>>>,
    },
    Encerrar {
        resposta: SyncSender<usize>,
    },
}
```

Três propriedades aparecem de graça:

1. **ownership claro:** ao enviar `Comando::Inserir`, os bytes saem do
   chamador e passam a ser do ator; não há referência compartilhada ao mapa.
2. **serialização:** o loop do ator processa um comando por vez, então a ordem
   das escritas é a ordem em que chegaram ao canal.
3. **resposta desacoplada:** o canal de resposta tem capacidade 1; o ator não
   bloqueia se o chamador sumir (uso de `try_send` evita travar o loop).

O preço é que uma operação lenta dentro do ator atrasa todas as seguintes. Se
um comando fizer I/O pesado, ele deve virar tarefa separada ou mensagem para
outro ator. No Módulo 01, o ator só acessa memória.

## Canal limitado, bloqueio e supervisão

Um `sync_channel(4)` faz `send` bloquear quando a fila está cheia. Isso é
**backpressure**: o produtor desacelera em vez de a memória crescer sem limite.
Para a CLI, bloquear é aceitável; para um servidor, o tempo de espera precisa
de timeout e o chamador precisa poder cancelar (Módulo 02 e 03).

O exemplo usa canais de resposta separados, então não há ciclo de espera no
mesmo canal. Em um sistema maior, evite que o ator espere por outro ator
enquanto segura o próprio processamento, a menos que o grafo seja acíclico e os
timeouts estejam definidos.

**Supervisão** é separar “quem falha” de “quem decide o que fazer”. Se o ator
entra em panic, a thread morre, o canal de comandos fecha e quem chama recebe
`Desconectado`. Em um supervisor de verdade, o loop de supervisão observa o
`JoinHandle`, registra a falha, recria o ator e restaura o estado a partir do
WAL/snapshot (módulos de persistência). No exemplo, o `main` faz o papel
mínimo de supervisor: se o `join` retornar erro, o processo falha com uma
mensagem clara.

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod19/ator-comando.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
sku-1 = abc
ator encerrado com 2 chaves
```

`Ator::encerrar(self)` consome `self`, impedindo que outro handle continue
tentando enviar comandos depois do encerramento. O `JoinHandle` espera o loop
sair antes de `main` terminar. Em produção, esse `self` seria um handle
clonado com um estado “fechado” compartilhado, porque vários chamadores podem
possuir clones; a operação de encerrar precisa de coordenação explícita.

## Erros comuns

| Erro | Consequência | Correção |
| --- | --- | --- |
| ator bloqueia em `recv` de outro ator sem timeout | deadlock ou atraso em cascata | timeouts, canais de erro e topologia acíclica |
| `sync_channel` ilimitado (`channel`) para tudo | memória cresce sem controle | use `sync_channel` com capacidade medida e backpressure |
| loop do ator faz I/O pesado | serializa todo o sistema | delegue trabalho lento a worker e responda depois |
| panic no ator sem tratamento | thread morre e chamadores recebem `SendError` sem saber por quê | supervisão, métricas de falha e estado recuperável |
| ator “porque é moda” | complexidade sem ganho | comece com módulos e lock; extraia ator quando houver ganho mensurável |
| `Arc<Mutex<T>>` e ator ao mesmo tempo | duas fontes de serialização | escolha uma unidade de ownership por estado |

## Resumo

- Topologia define ownership, concorrência e isolamento de falha; não é só
  desenho de caixas.
- No `armazem`, monólito modular vem primeiro; ator entra quando há ganho real
  de serialização ou recuperação.
- Comandos movem dados e carregam canais de resposta; canais limitados dão
  backpressure.
- Supervisão decide o que fazer com a falha de um ator; o estado precisa ser
  reconstruível.
- O estado do ator é privado: nenhum `MutexGuard` ou referência ao mapa vaza.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="4-topologia-atores"
/>

A topologia só é sustentável se a operação for tratada como requisito desde o
primeiro dia: [Operação como requisito de arquitetura](./5-operacao-arquitetura.md).
