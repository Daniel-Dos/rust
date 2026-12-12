---
sidebar_position: 2
sidebar_label: Canais e backpressure
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Canais e backpressure

## Objetivo

Ao final desta aula, você será capaz de:

- enviar valores entre threads com `mpsc::channel` e receber com um único
  `Receiver`;
- limitar a fila com `sync_channel` para aplicar backpressure em vez de
  acumular na memória;
- clonar o `Sender` para vários produtores e fechar a fila corretamente com
  desconexão;
- dividir o consumo entre workers compartilhando o `Receiver` com
  `Arc<Mutex<_>>` sem segurar o lock durante o processamento.

## O problema: compartilhar memória ou compartilhar o trabalho?

Na aula anterior, threads **emprestaram** dados. Para um pool de workers,
isso vira um `Vec` gigante atrás de lock, com todo mundo disputando acesso.
Existe o modelo oposto, o slogan do Go, que o Rust Book adota no capítulo
16: *não comunique compartilhando memória; compartilhe memória comunicando*.
Cada item de trabalho é **movido** por um canal até um worker, que vira o
único dono dele enquanto processa. Quem enviou não usa mais aquele valor
(o compilador garante: usar depois do `send` é E0382).

## Duas metades, um receptor

Um canal `std::sync::mpsc` (multi-producer, single-consumer):

- `Sender<T>` é **clonável**, cada produtor recebe um clone;
- `Receiver<T>` **não** é clonável, existe um único consumidor. (É a
  diferença para o `crossbeam-channel`, crate externa: lá o receiver também
  é clonável.)
- `send` move o valor; `recv` bloqueia até chegar item ou até **todos** os
  `Sender` caírem (desconexão), quando devolve `Err`.
- Iterar `for item in &rx` termina exatamente na desconexão.

```rust showLineNumbers
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send("oi".to_owned()).unwrap();
    }); // o tx é dropado aqui: canal fecha

    for recebido in &rx {
        println!("recebido: {recebido}");
    } // só sai do loop quando todos os Sender caíram
}
```

O `unwrap()` no `send` merece uma palavra: ele entra em panic se o receiver
já caiu. Neste exemplo é aceitável (produtor sem destino não tem o que
fazer), mas num worker real trate o `SendError`, esse erro é o sinal limpo
de "o consumidor foi embora".

## Fila ilimitada vs backpressure

Na importação, ler as linhas do arquivo é rápido; validar cada linha é o trabalho caro. Sem limite,
a leitura empilha itens na heap enquanto os workers validam devagar. **Backpressure** é o sinal do
consumidor lento voltando ao produtor: a fila limitada troca acúmulo de memória por espera do produtor.

- `mpsc::channel()` é **ilimitado**: `send` nunca bloqueia por falta de espaço; produtor rápido
  com consumidor lento faz a fila crescer sem teto.
- `mpsc::sync_channel(bound)` é **limitado**: aceita `bound` itens esperando; cheia, cobra o produtor
  na hora. `bound = 0` é rendezvous: cada `send` só volta quando um `recv` emparelha.

- **Fila cheia, `send` bloqueante:** bloqueia até um `recv` liberar vaga; o produtor passa a andar
  no ritmo do consumidor.
- **Fila cheia, `try_send`:** `Err(TrySendError::Full(valor))` devolve o valor na hora; a política é sua.

Bound pequeno demais deixa workers ociosos; grande demais empilha memória e aumenta a latência.
Comece com `2 × nº de workers`.

No início do snippet do pool, a fila cheia aparece em thread única, sem timing: capacidade 2,
dois `try_send` aceitos e o terceiro recusado. O bound 2 é de propósito, para o `Full` aparecer.

:::warning[Deadlock clássico com canal cheio]
Fila limitada + produtor e consumidor na **mesma** thread = espera eterna:

```rust showLineNumbers
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel::<u32>(1);
    tx.send(1).unwrap();
    tx.send(2).unwrap(); // buffer cheio: bloqueia esperando um recv...
    let _ = rx.recv();   // ...que nunca chega: o recv é a linha seguinte
}
```

Este programa nunca termina: o `recv` vem depois do segundo `send` na mesma thread, e ninguém libera
a vaga. A cura é separar produtor e consumidor em threads ou tasks diferentes, ou usar `try_send`.
:::

## Múltiplos workers sobre um único receiver

Como o `Receiver` não clona, o pool clássico da `std` o embrulha uma vez:

```rust showLineNumbers
use std::sync::{Arc, Mutex};
use std::sync::mpsc::Receiver;

let receptor = Arc::new(Mutex::new(rx));
```

Cada worker faz `lock()` **só para tirar o próximo item** e solta o guard
antes de processar. Segurar o lock durante o processamento transforma o
pool em fila indiana (um worker por vez).

## Exemplo: pool com fila limitada

Aqui, um produtor (a `main`) envia os itens e dois workers consomem a
mesma fila, o padrão completo:

<InteractiveCodeSnippet
    src="code/mod11/canais.rs"
    allowExecute={true}
    allowEdit={true} />

```text
fila cheia: terceira tentativa recusada (Full)
um recv liberou vaga: item 10 saiu, novo try_send aceito: true
resultados ordenados: [0, 1, 4, 9, 16, 25]
```

O que observar:

- a primeira linha é a fila cheia acontecendo de forma observável e
  determinística: capacidade 2 ocupada por dois `try_send`, terceiro recusado
  com `Full`, tudo em thread única com `try_send` e `recv`, sem `sleep` nem
  corrida de threads. A segunda linha confirma que o `recv` liberou vaga e o
  novo `try_send` foi aceito. É o mesmo limite que, com `send`, viraria
  espera do produtor;
- a ordem de chegada dos resultados é **não determinística** (quem termina
  primeiro manda primeiro), por isso o exemplo ordena antes de imprimir.
  Saída de programa concorrente só é confiável depois de ordenada ou
  agregada;
- o `drop(tx)` depois de enviar tudo é o que permite aos workers saírem do
  `recv` com `Err` e encerrarem, sem ele, o `for`/`loop` nunca termina
  (sintoma: programa que trava no fim, sem erro nenhum);
- o guard do `Mutex<Receiver>` vive num bloco interno `{ ... }`: escopo
  curto de propósito.

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Fila infinita | memória cresce se produzir > consumir | `sync_channel(bound)` |
| Programa trava no fim | um `Sender` (original ou clone) nunca foi dropado | `drop(tx)` e drope os clones ao acabar |
| `sending on a closed channel` | `send` depois que o receiver caiu | trate o `SendError` em vez de `unwrap` cego |
| Workers serializam | guard do receiver segurado no processamento | bloco `{}` só para o `recv` |
| Deadlock imediato | produtor = consumidor na mesma thread com fila cheia | threads separadas para produzir e consumir |
| Tentar clonar o `Receiver` | ele não implementa `Clone` | um receiver só, em `Arc<Mutex<_>>` |

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro, representando o desenho produtor-consumidor de um canal."
    caption="Canal é fronteira: a posse atravessa; a memória compartilhada, não."
    size="medium"
/>

</div>
</div>

## Resumo

- Canal move posse: quem envia não usa mais o valor.
- `channel` é ilimitado; `sync_channel(bound)` bloqueia o produtor quando
  cheio, backpressure em vez de memória infinita.
- `Sender` clona (vários produtores); `Receiver` é único, workers o
  dividem via `Arc<Mutex<Receiver>>`, com lock só no `recv`.
- Desconexão fecha a fila: `recv` vira `Err` quando **todos** os `Sender`
  caem. Esquecer um `drop` é o hang mais comum do módulo.

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="2-canais-backpressure"
/>

Canais resolvem comunicação; e quando o estado é **mutável e
compartilhado** por natureza? Próxima aula:
[Estado compartilhado](./3-estado-compartilhado.md).
