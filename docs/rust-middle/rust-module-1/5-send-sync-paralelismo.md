---
sidebar_position: 5
sidebar_label: Send, Sync e paralelismo
---

import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# `Send`, `Sync` e paralelismo

## Objetivo

Ao final desta aula, você será capaz de:

- definir `Send` (posse transferível) e `Sync` (`&T` compartilhável) sem
  decorar a especificação;
- prever quais tipos dos guards atuais podem ou não atravessar threads;
- ler um E0277 até o tipo culpado e corrigi-lo (`Rc` → `Arc`,
  `RefCell` → `Mutex`/`RwLock`, guard fora da closure);
- reconhecer quando um `Vec` de tarefas pede uma pool pronta, e ver, só
  como amostra, como o `rayon` escreve isso.

## O problema: o código funcionava numa thread só

O `catalogo-api` do básico usa `Rc`/`RefCell` em algum canto, ou um guard de
`Mutex` vive tempo demais dentro de uma closure. Ao mover esse código para
um pool, o compilador devolve um E0277 gigante. A boa notícia: a mensagem
nomeia o culpado na primeira linha. Esta aula é sobre ler essa linha
corretamente nas três formas mais comuns.

## As duas perguntas que o compilador faz

`Send` e `Sync` são *marker traits*, não têm métodos; são etiquetas de
segurança que os tipos recebem automaticamente a partir dos componentes:

- **`Send`**: "a posse deste valor pode mudar de thread?" Quase tudo é
  `Send`, inclusive `RefCell<T>` e `Cell<T>` (quando o conteúdo pode
  viajar): mover não é o problema. As exceções que importam aqui são
  `Rc<T>` (contagem de referência não atômica) e os guards
  `MutexGuard`/`RwLockReadGuard`/`RwLockWriteGuard`.
- **`Sync`**: "`&T` pode ser compartilhado entre threads?" Ou seja: vários
  `&T` no ar ao mesmo tempo é seguro? `Mutex<T>`, `RwLock<T>`, atomics e
  `Arc<T>` (quando `T: Send + Sync`) são `Sync`. `Cell`/`RefCell` não são
  (mover um `RefCell` para outra thread é `Send`; deixar vários `&RefCell`
  vivos em threads diferentes não é): o borrow-checking delas é em runtime
  e não é thread-safe.

| Tipo | `Send` | `Sync` | Motivo em uma frase |
| --- | --- | --- | --- |
| `String`, `Vec<T>`, `i32` | sim | sim | dados comuns, sem estado de thread |
| `Arc<T>` | se `T` for `Send + Sync` | se `T` for `Send + Sync` | contagem atômica |
| `Rc<T>` | **não** | **não** | contagem de referência não atômica |
| `Mutex<T>` / `RwLock<T>` | se `T: Send` | `Mutex`: se `T: Send`; `RwLock`: se `T: Send + Sync` | o lock é a sincronização |
| `RefCell<T>` / `Cell<T>` | sim, se `T: Send` (pode mover) | **não** (não pode compartilhar `&`) | borrow em runtime, pensado para uma thread |
| `MutexGuard<'_, T>` | **não** | **não** | o guard é dono do lock *nesta* thread |
| `Receiver<T>` (mpsc) | sim | não (é único) | um consumidor por canal |

:::info[Por que o guard não é `Send`?]
Se um `MutexGuard` pudesse mudar de thread, a thread que liberou o lock ao
soltar o guard seria uma, e quem pegou o lock seria outra, quebra o
protocolo de exclusão mútua que o `Mutex` promete (e o SO pode nem permitir
desbloquear um lock de outra thread). Por isso o compilador exige que você
trabalhe com o dado **e solte o guard na mesma thread** que o pegou: copie o
valor para fora, feche o escopo, e só então entregue o resultado.
:::

## E0277 lido e corrigido

### Caso 1: `Rc` onde devia ser `Arc`

```rust showLineNumbers
use std::rc::Rc;
use std::sync::Mutex;
use std::thread;

fn main() {
    let contador = Rc::new(Mutex::new(0));
    let c = Rc::clone(&contador);
    // ERRO de propósito: Rc não é Send.
    let h = thread::spawn(move || *c.lock().unwrap() += 1);
    h.join().unwrap();
}
```

```text
error[E0277]: `Rc<std::sync::Mutex<i32>>` cannot be sent between threads safely
  |
  |     let h = thread::spawn(move || *c.lock().unwrap() += 1);
  |             ------------- -------^^^^^^^^^^^^^^^^^^^^^^^
  |             |             `Rc<...>` cannot be sent between threads safely
  |
  = help: within `{closure}`, the trait `Send` is not implemented for `Rc<std::sync::Mutex<i32>>`
```

Leitura em três passos: (1) a primeira linha nomeia a exigência e o tipo;
(2) o `help` diz qual trait falta (`Send`); (3) a nota aponta a closure e o
`spawn` que impôs o bound. A correção não é lutar com bounds: é trocar o
*par*, `Rc` nasceu para uma thread (sempre que você vê `Rc`, pergunte se o
uso cruza threads), e o par com `Mutex` aqui é `Arc<Mutex<_>>`:

```rust showLineNumbers
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let contador = Arc::new(Mutex::new(0));
    let c = Arc::clone(&contador);

    // unwrap aqui: exemplo mínimo, panic inesperado deve aparecer
    // (o porquê de unwrap em join/lock está nas aulas 1 e 3).
    let h = thread::spawn(move || *c.lock().unwrap() += 1);
    h.join().unwrap();

    println!("contador: {}", contador.lock().unwrap()); // contador: 1
}
```

### Caso 2: `RefCell` compartilhado

Compartilhando um `&RefCell` entre threads via `thread::scope` (duas
closures lendo o mesmo `RefCell`):

```text
error[E0277]: `RefCell<i32>` cannot be shared between threads safely
  |
  |         s.spawn(|| *c.borrow_mut() += 1);
  |           ----- ^^^^^^^^^^^^^^^^^^^^^^^ `RefCell<i32>` cannot be shared between threads safely
  |
  = help: the trait `Sync` is not implemented for `RefCell<i32>`
  = note: if you want to do aliasing and mutation between multiple threads,
          use `std::sync::RwLock` instead
```

Este erro fala de `Sync`, não de `Send`: o problema não é *mover* o
`RefCell`, é deixar vários `&RefCell` vivos em threads ao mesmo tempo. A
correção sugerida pelo próprio compilador vale para o par inteiro: dentro
da thread, `RefCell` continua válido; compartilhando entre threads,
`Mutex`/`RwLock`.

### Caso 3: guard existe demais

O guard nasceu na `main` e a closure do `spawn` tentou levá-lo junto:

```text
error[E0277]: `std::sync::MutexGuard<'_, i32>` cannot be sent between threads safely
  |
  |     thread::spawn(move || println!("{guard:?}")).join().unwrap();
  |     ------------- -------^^^^^^^^^^^^^^^^^^^^^^
  |
  = help: within `{closure}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, i32>`
```

O guard foi criado na `main` e a closure tentou carregá-lo. A correção é
estrutural: pegue o lock **dentro** da thread que vai usar o guard, ou copie
o dado para fora e solte o guard antes de entregar qualquer coisa.

:::warning[Nunca implemente `Send`/`Sync` na mão para "destravar" o erro]
`unsafe impl Send for MeuTipo` existe, mas desliga exatamente a proteção que
motivou o E0277. Se um worker pool pede isso, o desenho está errado: o tipo
certo (`Arc`, `Mutex`, canal, ou mover a posse) resolve sem `unsafe`.
:::

## Paralelismo de dados: dividir o `Vec`

Com `thread::scope` e fatias, o paralelismo manual já funciona, foi a
aula 1. Para coleções grandes, você não quer escrever chunking, pool e
work-stealing na mão. É o nicho do **`rayon`**: iteradores paralelos sobre
a mesma API de adaptadores que você já conhece do básico (`map`, `filter`,
`sum`...), com pool global e divisão inteligente de tarefas.

:::info[Amostra: rayon (não é domínio exigido deste módulo)]
O `rayon` é crate externa, não roda no editor interativo desta aula.
Crie um projeto Cargo com a dependência abaixo e rode localmente. Os
bounds da API (`Fn + Sync + Send` nas closures, `Item: Send`) são os mesmos
`Send`/`Sync` desta aula cobrando coerência.

```toml showLineNumbers
[package]
name = "catalogo-paralelo"
version = "0.1.0"
edition = "2024"

[dependencies]
rayon = "1"
```

```rust showLineNumbers
use rayon::prelude::*;

fn main() {
    let precos = vec![10, 25, 7, 40];

    let total: i32 = precos.par_iter().sum();
    let dobros: Vec<i32> = precos.par_iter().map(|p| p * 2).collect();

    println!("rayon (amostra): {total}"); // rayon (amostra): 82
    println!("dobros: {dobros:?}");       // dobros: [20, 50, 14, 80]
}
```

Quando vale rayon: transformação CPU-bound sobre coleção grande e
independente, onde o chunking manual vira ruído. Quando não vale: I/O
(rayon é para CPU; trabalho bloqueante pede o modelo async do Módulo 10
do básico),
coleção minúscula (overhead da pool domina) e ordem de efeitos colaterais
importante (`collect` em iterador indexado preserva a ordem; efeitos
colaterais em `for_each` não têm ordem nenhuma). O Módulo 08 volta a este
ponto com medição.
:::

<div className="row">
<div className="col">

## Resumo

- `Send` = posse pode mudar de thread; `Sync` = `&T` pode ser compartilhado.
  Tipos compostos herdam a etiqueta dos componentes.
- `Rc` e `RefCell` são single-thread por desenho; compartilhando entre
  threads, os pares são `Arc` e `Mutex`/`RwLock`.
- `MutexGuard` não é `Send`: pegue o lock na thread que usa o guard, ou
  copie o dado e solte antes de entregar.
- E0277 se lê em três linhas: exigência, trait que falta, tipo culpado,
  e se corrige trocando o par de tipos, não com `unsafe impl`.
- `rayon` é a ferramenta para paralelismo de dados sobre coleções; aqui foi
  só uma amostra visual.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo, representando o compilador barrando em tempo de compilação o compartilhamento inseguro entre threads."
    caption="Send/Sync são etiquetas verificadas antes de rodar: o E0277 aparece na compilação, não em produção."
    size="medium"
/>

</div>
</div>

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="5-send-sync-paralelismo"
/>

Hora de juntar tudo: [Laboratório: worker pool `importador-produtos`](./6-laboratorio.md).
