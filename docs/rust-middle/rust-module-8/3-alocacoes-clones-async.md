---
sidebar_position: 3
sidebar_label: 3. Alocações, clones e async
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Alocações, clones e bloqueios em async

## Objetivo

- reconhecer alocações e clones escondidos no caminho quente;
- trocar `String` e `Vec` desnecessários por `&str`, slices e `Cow`;
- usar capacidade e `Arc` com critério, sem transformar o código em um quebra
  cabeça;
- identificar um `Mutex` segurado além do `.await` e um bloqueio dentro do
  runtime;
- mover trabalho bloqueante para `spawn_blocking` e aplicar backpressure com
  canais limitados.

<LessonFigure
    name="corrida"
    alt="Ferris correndo entre engrenagens e caixas de memória, mostrando alocações e tarefas disputando o mesmo trabalhador."
    caption="Alocação e bloqueio escondidos aparecem no perfil como custo que ninguém pediu."
    size="small"
    align="right"
/>

Um `clone()` de `String` parece barato quando o código lê bem. Multiplicado por
50 mil linhas, vira milhares de alocações e cópias no heap. O mesmo vale para
um `collect` intermediário que só existe para alimentar outro iterador, ou para
um `std::sync::Mutex` cujo guard atravessa um `.await`. Nada disso é erro de
compilação; é custo silencioso.

## Onde o desperdício aparece

- **`String` por registro:** `campos[0].to_string()` para usar o SKU só no
  hash. Um empréstimo `&str` evita a alocação.
- **`Vec` intermediário:** `collect` em um vetor só para filtrar ou agregar na
  linha seguinte. Encadeie iteradores ou processe em streaming.
- **`Vec::new` em laço quente:** cresce por dobra; `with_capacity` quando o
  tamanho é conhecido evita realocações e cópias.
- **Clones de estruturas inteiras:** clonar um `Registro` que contém `String`
  aloca cada campo de novo. Se o filtro só precisa ler, use referência.
- **`format!` em laço:** cada chamada cria uma `String`. Para chave de mapa
  simples, considere `&str`, enum ou índice.
- **`Arc`:** clonar um `Arc` é barato (incrementa um contador), mas não é
  gratuito; em laço muito quente, prefira empréstimo. `Arc<str>` é útil para
  compartilhar texto imutável entre tarefas.

`Cow<'a, str>` é a escolha quando o valor pode ser emprestado na maioria dos
casos e só precisa virar `String` em alguns. Ela guarda `Borrowed(&'a str)` ou
`Owned(String)` e só aloca quando chama `to_mut` ou `into_owned`.

## Medindo o efeito no contador

O exemplo abaixo usa um `GlobalAlloc` que conta alocações e bytes. A versão
com clones transforma cada campo em `String`, cria vetores intermediários e
clona a lista filtrada. A versão emprestada lê os campos como `&str` e agrega
no mesmo laço:

<InteractiveCodeSnippet
    src="code/mod18/alocacoes-clones.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
com clones: qtd=1600 total=5002000 alocacoes=23601 bytes=936402
emprestado: qtd=1600 total=5002000 alocacoes=0 bytes=0
mesmo resultado: true
```

Os números exatos de alocação podem variar com a versão da biblioteca padrão,
mas a diferença é o ponto: a versão emprestada não precisa de heap para
resumir campos numéricos de linhas já existentes. Em código real, a entrada
pode ser `&[String]` ou um buffer de bytes; quanto mais você mantém empréstimo
até o ponto de uso, menos pressão no alocador.

Cuidado com a direção oposta: guardar referências em structs exige lifetimes e
pode complicar a API pública. Em uma função interna de parsing, `&str` é
natural; em uma struct de domínio que será armazenada ou enviada para outra
thread, talvez `String` ou `Arc<str>` seja a escolha correta. Meça o ganho antes
de pagar a complexidade.

## Bloqueio escondido no `async`

O runtime do Tokio não transforma código bloqueante em assíncrono. Se um
handler chama `std::thread::sleep`, faz um parse pesado de CPU ou usa uma API
síncrona demorada, o worker fica preso. Em um runtime `current_thread`, todas
as outras tasks param. Em um `multi_thread`, perde-se um worker e a latência de
todo mundo sobe quando vários handlers fazem o mesmo.

O exemplo abaixo mostra a diferença em um runtime de thread única. O trabalho
simula 100 ms de bloqueio:

<InteractiveCodeSnippet
    src="code/mod18/async-bloqueio.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
direto: A inicio
direto: A fim (42)
direto: B rodou
direto: soma=43
spawn_blocking: A inicio
spawn_blocking: B rodou
spawn_blocking: A fim (42)
spawn_blocking: soma=43
mutex liberado antes do await: 1
```

Na primeira parte, a task B só roda depois que a task A termina o bloqueio. Na
segunda, `spawn_blocking` envia o trabalho para o pool de bloqueio do Tokio e
libera o worker; a task B roda durante a espera. Use `spawn_blocking` para CPU
pesada, parsers grandes e APIs bloqueantes (arquivo, driver síncrono). Como o
pool é compartilhado, não é para I/O assíncrono nem para tarefas infinitas.

## `Mutex` e `.await`

Um `std::sync::MutexGuard` não é `Send`. Se ele existir no momento de um
`.await`, a future deixa de ser `Send` e o `tokio::spawn` recusa a task com erro
de trait. A correção mais comum é soltar o lock antes de esperar:

```rust showLineNumbers
let valor = {
    let mut guard = estado.lock().unwrap();
    *guard += 1;
    *guard
};
tokio::task::yield_now().await;
```

No código, o escopo explícito deixa claro que o guard morre antes do `.await`.
Se a seção crítica precisar mesmo atravessar um `.await`, use
`tokio::sync::Mutex`, lembrando que ele é mais caro e deve ser reservado para
esse caso. Outra opção é guardar dados imutáveis em `Arc` e trocar o estado
com `Arcswap` ou um canal, evitando lock em volta de espera.

## Canais limitados e backpressure

Fila sem limite esconde o problema: o produtor acelera, o consumidor fica para
trás e a memória cresce até o processo ser morto. Um canal limitado
(`tokio::sync::mpsc::channel(capacidade)` ou
`std::sync::mpsc::sync_channel`) faz o produtor esperar quando o buffer está
cheio. Em Tokio, `send(...).await` aplica backpressure; `try_send` devolve
`Full` e permite decidir entre descartar, esperar ou degradar. Combine com
`Semaphore` quando o limite é de concorrência por recurso, não de fila. O
Módulo 02 aprofundou esses canais; aqui o ponto é olhar para a memória do
processo como sinal de backpressure ausente.

## Linha do tempo do bloqueio

```mermaid
sequenceDiagram
    participant W as Worker current_thread
    participant A as Task A (trabalho pesado)
    participant B as Task B
    participant P as Pool de bloqueio
    A->>W: bloqueia 100 ms
    W-->>B: Task B espera
    A->>W: termina
    W-->>B: Task B roda depois
    Note over A,P: Com spawn_blocking
    A->>P: envia trabalho
    A-->>W: await devolve o worker
    W-->>B: Task B roda durante
    P-->>A: resultado
```

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| milhares de alocações no parse | `to_string()` por campo e por linha | leia `&str` e só aloque o que precisa sobreviver |
| `Vec` cresce e copia muito | `Vec::new` em laço com tamanho conhecido | `Vec::with_capacity` ou `collect` direto do iterador |
| `collect` intermediário | um vetor só para filtrar logo em seguida | encadeie `filter`/`map` ou agregue em streaming |
| `future is not Send` no `spawn` | `MutexGuard` de `std` atravessando `.await` | solte o guard antes do `.await` ou use `tokio::sync::Mutex` |
| outras tasks atrasam sob carga | trabalho bloqueante ou CPU dentro do handler | `spawn_blocking` e limite de concorrência |
| memória cresce sem limite | canal sem capacidade ou produtor mais rápido | canal limitado e backpressure com `send().await` |
| otimização complicou sem ganho | troca de `String` por `Cow` onde não havia alocação | meça com contador e mantenha o tipo mais simples se o ganho não aparecer |

## Resumo

- Empréstimo (`&str`, slices) evita alocações no caminho quente; `Cow` serve
  para os casos mistos e `Arc` para compartilhar texto imutável entre tarefas.
- `collect` intermediário, `String` por registro e `Vec` sem capacidade são
  alvos clássicos de redução de alocações.
- Nunca segure um `MutexGuard` de `std` através de um `.await`.
- Trabalho bloqueante ou CPU pesada sai do worker com `spawn_blocking`.
- Canais limitados aplicam backpressure e evitam crescimento de memória.

<LessonComplete
    moduleId="rust-middle-module-8"
    lessonId="3-alocacoes-clones-async"
/>

Com o código mais enxuto, falta usar os núcleos de CPU onde vale a pena:
[Paralelismo com rayon](./4-paralelismo-rayon.md).
