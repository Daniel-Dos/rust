---
sidebar_position: 2
sidebar_label: 2. Pin e combinadores
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `Pin`, `Unpin` e combinadores seguros

## Objetivo

- explicar por que um future `async` pode ser auto-referencial e por que mover
  depois de pollar seria inseguro;
- usar `Pin<Box<T>>`, `pin!` e `Pin::new` corretamente;
- entender `Unpin` como opt-out seguro e não como “tipo sem pin”;
- escrever combinadores como `Par` e `Selecionar` sem `unsafe`;
- reconhecer quando uma projeção pinada precisaria de `unsafe` (Módulo 06).

<LessonFigure
    name="owner"
    alt="Ferris segurando um objeto fixado em uma base, representando um valor que não pode ser movido depois de ser pinado."
    caption="Pin é uma promessa de endereço estável: depois de começar a ser pollado, o future fica onde está."
    size="small"
    align="right"
/>

No Módulo 02, ownership era sobre quem podia mover e emprestar valores. Um
future `async` complica essa conta: ele guarda variáveis locais entre
`await`s em campos da máquina de estados. Se uma variável local for uma
referência para outra variável local (ou para um buffer próprio), mover o
future para outro endereço deixa a referência apontando para o lugar errado.
O `Pin` existe para impedir exatamente isso.

## Por que mover um future pode ser inseguro

Considere uma `async fn` que cria um `String`, pega um `&str` para ele e
depois espera:

```rust showLineNumbers
async fn espera_com_referencia() {
    let texto = String::from("armazem");
    let fatia: &str = &texto;
    espera_io().await;
    println!("{fatia}");
}
```

O compilador transforma isso em uma máquina de estados parecida com:

```text
struct Future {
    texto: String,
    fatia: &'a str, // aponta para o campo `texto` do próprio future
    ...
}
```

`fatia` aponta para `texto` dentro do mesmo valor. Se o future for movido
depois que `fatia` foi calculada, o ponteiro continua apontando para o
endereço antigo. O Rust não consegue provar que isso não acontece se você
tiver um `&mut Self` livre; por isso `poll` recebe `Pin<&mut Self>`.

## `Pin` e `Unpin` em uma tabela

A tabela resume o que cada construção garante; note que `Pin` é uma promessa
sobre o endereço, não um tipo mágico que impede todo movimento:

| Tipo/operação | O que garante |
| --- | --- |
| `Pin<&mut T>` | promete que `T` não será movido enquanto esse pin existir (se `T: !Unpin`) |
| `Pin<Box<T>>` | aloca `T` no heap e mantém o endereço estável até o `Box` morrer |
| `std::pin::pin!(x)` | fixa `x` no stack pelo escopo atual; não pode ser movido depois |
| `T: Unpin` | mover `T` é seguro mesmo depois de “pinado”; `Pin<&mut T>` libera `get_mut()` |
| `T: !Unpin` | precisa ser fixado com `Box::pin`/`pin!` antes de ser pollado; o tipo opta por não ser movido depois de pinado |

`Unpin` é uma promessa **segura** que o tipo faz: “eu não me importo de ser
movido, mesmo depois de pinado”. A maioria dos tipos de dados (`u32`, `String`,
`Vec<T>`) é `Unpin`. Futures gerados por `async` normalmente são `!Unpin`
porque podem conter auto-referências; o `PhantomPinned` é a forma de dizer ao
compilador que um tipo de exemplo também é `!Unpin`.

O snippet abaixo exercita os dois lados: um `u32` `Unpin` aceita `Pin::new`, e
um tipo com `PhantomPinned` é fixado com `Box::pin`; o future de um bloco
`async` é fixado no stack com `pin!`.

<InteractiveCodeSnippet
    src="code/mod21/pin-unpin.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
numero=11
fixo=7
futuro fixado no stack
```

Para `!Unpin`, `Pin<&mut T>` não oferece `DerefMut`: você não consegue um
`&mut T` livre, porque isso permitiria `std::mem::swap` e moveria o valor. O
que existe é `Pin::as_mut`, métodos que aceitam `Pin<&mut Self>` e `Pin::set`.
`Pin::set` está disponível também para `!Unpin`: ele sobrescreve o valor no
mesmo endereço, executando o `Drop` do valor anterior antes, sem mover a
memória pinada. Quem exige `T: Unpin` é `Pin::get_mut`, que entrega um `&mut T`
livre. Projetar um campo pinado de uma struct própria
sem `unsafe` exige cuidado (ou crates como `pin-project`); a projeção manual
com `unsafe` fica para o Módulo 06.

## Combinadores seguros

Um combinador de futures normalmente precisa pollar vários futures internos e
guardar resultados parciais. A forma segura de fazer isso é colocar cada
future em `Pin<Box<_>>` e guardar os resultados parciais em `Box` (ou em um
`Option<Box<T>>`), o que mantém a struct externa `Unpin` e permite
`self.get_mut()` sem `unsafe`.

O exemplo implementa `Par`: ele só devolve `Ready` quando os dois futures
terminaram e devolve os dois valores em uma tupla.

<InteractiveCodeSnippet
    src="code/mod21/combinador-seguro.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
a=20 b=22
soma=42
```

Repare em dois cuidados:

1. **Não repollar um future depois de `Ready`.** O `Par` guarda o resultado e
   define o campo interno como `None`; assim o future já concluído não é
   chamado de novo.
2. **O waker é repassado aos dois lados.** Cada `poll` interno recebe o mesmo
   `Context`; se um deles ficar `Pending`, o waker do combinador será acordado
   quando ele tiver progresso.

O `armazem-runtime` usa a mesma técnica em `Selecionar` e `Timeout`. Em
`Selecionar`, o perdedor é dropado quando o vencedor resolve, o que nos leva
ao cancelamento na Aula 3. O `Timeout` guarda o future interno em
`Pin<Box<F>>` e o `Sleep` em `Pin<Box<Sleep>>`; ambos são `Unpin` como
struct, então não há projeção insegura.

## No `armazem`: onde o `Pin` aparece

No runtime do laboratório:

- o `Executor` guarda cada tarefa destacada como
  `Pin<Box<dyn Future<Output = ()>>>`;
- `block_on` fixa o future raiz com `std::pin::pin!` no stack;
- `Timeout<F>` e `Selecionar<A, B>` guardam os futures internos em
  `Pin<Box<_>>` e são `Unpin` por composição;
- nenhum combinador usa `unsafe`: a garantia de endereço estável vem do
  `Box::pin` e do `pin!`.

O `Pin` também explica por que um future `!Unpin` não pode ser passado a
`Pin::new`: o compilador recusa `Pin::new(&mut async_bloco)` porque o tipo não
promete `Unpin`. A correção é `Box::pin(async_bloco)` ou `pin!(async_bloco)`.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| tentar `Pin::new` em future `!Unpin` | erro de compilação | `Box::pin` ou `std::pin::pin!` |
| mover um future depois de pollar | viola o contrato de `Pin`; risco de ponteiro pendurado | mantenha-o dentro de `Pin<Box<_>>` ou `pin!` |
| querer `&mut T` de `Pin<&mut T>` com `T: !Unpin` | não existe `DerefMut` | use métodos que aceitam `Pin<&mut Self>` ou projete com cuidado |
| projetar campos pinados com `get_mut` | só compila se a struct inteira for `Unpin` | use `Pin<Box<_>>` nos campos internos ou `pin-project`/`unsafe` justificado |
| pollar um future já concluído | contrato violado | guarde o resultado e remova/desative o future |
| assumir que todo future é `Send`/`Unpin` | limites errados na API | declare os bounds onde a operação realmente exige |

## Resumo

- Futures `async` podem ser auto-referenciais; `Pin` impede que o endereço mude
  depois que o polling começa.
- `Unpin` é opt-out seguro; `!Unpin` exige `Box::pin` ou `pin!`.
- `Pin<Box<F>>` e `pin!` resolvem combinadores sem `unsafe`; projeção manual é
  assunto do módulo de `unsafe`.
- Combinadores devem guardar resultados, não repollar futures concluídos e
  repassar o mesmo `Context` a todos os ramos.
- No `armazem`, `Executor`, `Timeout` e `Selecionar` usam `Pin<Box<_>>`; o
  future raiz usa `pin!`.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="2-pin-unpin-combinadores"
/>

Com o contrato de `Pin` claro, falta entender o que significa cancelar um
future no meio do caminho: [Cancelamento, `Drop` e cancel-safety](./3-cancelamento-drop-cancel-safety.md).
