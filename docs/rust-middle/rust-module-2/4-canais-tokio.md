---
sidebar_position: 4
sidebar_label: Canais e sincronização do Tokio
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Canais e sincronização do Tokio

## Objetivo

Ao final desta aula, você será capaz de:

- trocar itens entre tasks com `mpsc` limitado e explicar o papel do
  `send().await`;
- compartilhar o `Receiver` entre workers com `Arc<tokio::sync::Mutex<_>>`;
- distinguir `watch` (último valor) de `Notify` (sinal sem valor);
- limitar concorrência com `Semaphore` sem criar um pool manual;
- escolher a primitiva certa para cada tipo de coordenação.

## `mpsc`: a fila que aplica pressão

O `tokio::sync::mpsc` tem a mesma divisão de papéis do `std`: `Sender` clona,
`Receiver` não. A diferença é a API assíncrona:

```rust showLineNumbers
let (tx, mut rx) = tokio::sync::mpsc::channel::<Item>(100);

tokio::spawn(async move {
    tx.send(item).await.unwrap(); // espera se a fila estiver cheia
});

while let Some(item) = rx.recv().await {
    processar(item).await;
}
```

- `channel(capacidade)` exige capacidade **maior que zero**; a fila é limitada
  por padrão. Isso é o oposto do `mpsc::channel()` do `std`, que é ilimitado.
- `send().await` devolve a vez quando a fila está cheia: backpressure de graça.
- `try_send` devolve `Full(valor)` na hora, para quando você não pode esperar.
- `recv().await` devolve `None` quando todos os `Sender` caíram.

Um `Receiver` só pode ter um dono. Para vários workers, o padrão é o mesmo do
Módulo 01, com o `Mutex` do Tokio:

```rust showLineNumbers
let receptor = Arc::new(tokio::sync::Mutex::new(rx));
```

O guard do `tokio::sync::Mutex` é `Send`, então pode atravessar `await`. Mesmo
assim, segure-o só para o `recv`: validação e I/O ficam fora do lock.

## `watch`: o último valor importa

`watch` é um canal de **estado**: cada `send` substitui o valor anterior, e quem
chega depois lê o atual. Serve para configuração, progresso e sinal de parada.

```rust showLineNumbers
let (tx, mut rx) = tokio::sync::watch::channel(false);

rx.changed().await.unwrap(); // espera uma nova versão
if *rx.borrow() {
    // parada pedida
}
```

- O receiver é clonável: todos veem o mesmo valor.
- `borrow()` lê sem marcar como visto; `borrow_and_update()` marca.
- `changed()` é cancel-safe e resolve quando o valor muda (ou o sender cai).

## `Notify`: um toque, sem valor

`Notify` não carrega dado: ele serve para acordar quem está esperando. É o
equivalente assíncrono de uma condição:

```rust showLineNumbers
let sinal = Arc::new(tokio::sync::Notify::new());

sinal.notified().await; // dorme até notify_one/notify_waiters
```

`notify_one` guarda uma permissão se ninguém estiver esperando, então o próximo
`notified().await` retorna imediatamente. `notify_waiters` não guarda: só acorda
quem já está esperando. Para “acorde e veja o estado”, prefira `watch`; para
“aconteceu um evento”, `Notify`.

## `Semaphore`: limite de concorrência

Nem todo limite é de fila. Às vezes o recurso é externo (um banco com 10
conexões, uma API com rate limit) e você quer no máximo N operações ao mesmo
tempo, sem enfileirar trabalho:

```rust showLineNumbers
let sem = Arc::new(tokio::sync::Semaphore::new(2));

let _permit = sem.acquire().await.unwrap();
fazer_chamada().await; // no máximo 2 destas ao mesmo tempo
// o permit volta ao semáforo quando `_permit` cai
```

O permit é RAII: esqueça o `drop` manual. Diferente de um pool de workers, o
`Semaphore` não distribui trabalho; ele só limita quantos já estão em execução.

## Qual primitiva usar

| Necessidade | Primitiva | Por quê |
| --- | --- | --- |
| distribuir itens entre tasks | `mpsc` | fila com backpressure e fechamento |
| manter o último estado para vários leitores | `watch` | cada leitor vê o valor atual |
| acordar quem espera um evento | `Notify` | sem valor, só o sinal |
| limitar chamadas simultâneas | `Semaphore` | permit RAII, sem fila de itens |
| transmitir cada valor para todos | `broadcast` | cada receiver recebe a sequência |

## Exemplo: as quatro primitivas juntas

<InteractiveCodeSnippet
    src="code/mod12/canais-tokio.rs"
    allowExecute={true}
    allowEdit={true} />

```text
mpsc: [1, 2, 3]
watch: pronto
notify: sinal recebido
semaphore: soma 6, vagas 2
```

O que observar:

- o `for` produz mais rápido que o consumo, mas `send().await` segura o produtor
  quando os 2 slots enchem; no fim, `drop(tx)` fecha a fila e encerra o `recv`;
- o `watch` entrega `pronto`, o valor mais recente, para um receiver criado
  antes da mudança;
- `notify_one` acorda exatamente um waiter;
- o `Semaphore(2)` processa três tasks com no máximo dois permits ativos; ao
  final, as duas vagas voltaram (RAII).

:::info[`broadcast` e `oneshot`]
`broadcast` entrega **cada** valor a todos os receivers (útil para eventos),
mas um receiver lento pode ficar para trás e receber `Lagged`. `oneshot` entrega
um único valor para um único receiver, ótimo para o retorno de uma task. Nenhum
dos dois é obrigatório para este módulo.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| `channel(0)` | panic na criação | capacidade maior que zero |
| `send` sem `await` | o compilador recusa; a fila não recebe | `send(...).await` |
| Guard do receptor durante I/O | workers serializados | bloco curto só para o `recv` |
| Usar `watch` para fila | valores antigos somem | `mpsc` para itens, `watch` para estado |
| `Notify` esperando valor | não há valor; o sinal se perde | use `watch` ou `mpsc` |
| Esquecer o permit vivo | o limite não vale | mantenha o `_permit` no escopo |
| `Semaphore` como fila de trabalho | tasks demais criadas de uma vez | limite também a criação ou use `mpsc` |

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro desenhando canais entre tasks, representando mpsc, watch, Notify e Semaphore."
    caption="Cada primitiva responde a uma pergunta diferente."
    size="medium"
/>

</div>
</div>

## Resumo

- `mpsc` do Tokio é limitado por padrão; `send().await` aplica backpressure e
  `recv` retorna `None` quando todos os senders caem.
- Um `Receiver`, vários workers: `Arc<tokio::sync::Mutex<Receiver>>`, lock curto.
- `watch` guarda o último valor; `Notify` sinaliza sem valor; `Semaphore` limita
  concorrência com permit RAII.
- Escolha pela pergunta: fila, estado, evento ou limite.

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="4-canais-tokio"
/>

Falta o outro lado do `Send`: futures que **não** podem cruzar threads. Próxima
aula: [`Send`, futures locais e runtime manual](./5-send-local-runtime.md).
