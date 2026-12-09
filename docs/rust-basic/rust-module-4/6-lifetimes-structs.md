---
sidebar_position: 6
sidebar_label: Lifetimes em structs e métodos
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Lifetimes em structs e métodos

Structs do Módulo 02 guardavam `String`, `u32`, `f64`: tipos com posse. Mas uma
struct também pode guardar uma referência, como um trecho de texto que pertence a
outro lugar. Para isso, ela precisa declarar o lifetime, e o compilador passa a
garantir que a struct não sobreviva ao dado original.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar uma struct com campo de referência;
- escrever `impl<'a>` e métodos que devolvem `&'a str`;
- entender por que `'static` não é solução para qualquer erro;
- reconhecer o que mudou nos temporários da edition 2024;
- consultar a cheat sheet de ownership, referências e elision.

## Struct com referência

O lifetime vai na declaração do tipo e no campo:

<InteractiveCodeSnippet
    src="code/mod4/lifetime-struct.rs"
    allowExecute={true}
    allowEdit={true} />

`struct Trecho<'a>` diz: "um `Trecho` não vive mais que o `&'a str` que ele
guarda". `impl<'a> Trecho<'a>` repete o parâmetro para que os métodos saibam de
qual lifetime estão falando.

`primeira_palavra(&self) -> &'a str` devolve um pedaço do texto original, então o
retorno tem o lifetime `'a`, não o de `self`. É uma distinção sutil: o método
empresta `self` só durante a chamada, mas o pedaço devolvido continua ligado ao
texto de origem.

:::info[Quando não usar referência em struct]
Se a struct precisa ser independente do dado original, guarde o valor com posse
(`String` em vez de `&str`, `Vec<T>` em vez de `&[T]`). Guardar referência é uma
otimização para evitar cópia, não um objetivo em si.
:::

## `'static`

`'static` é um lifetime especial: a referência **pode** viver durante toda a
execução do programa. Literais de texto são `'static` porque os bytes ficam no
binário:

<InteractiveCodeSnippet
    src="code/mod4/lifetime-static.rs"
    allowExecute={true}
    allowEdit={true} />

O Book é direto: quando o compilador sugere `'static`, geralmente o problema não
é falta de `'static`, e sim uma referência a um dado local. Adicionar `'static`
só empurra o erro adiante ou exige vazar memória. Prefira devolver o valor com
posse.

`'_` é o atalho para "um lifetime que não vou nomear", útil em assinaturas como
`impl fmt::Display for Trecho<'_>`.

## Edition 2024 e temporários

A edition 2024 mudou **quando** temporários são destruídos em dois casos que
afetam empréstimos: a expressão final de um bloco e o scrutinee de `if let`.

O caso a seguir passou a compilar na edition 2024, porque o temporário de
`borrow()` é destruído antes de `c`:

<InteractiveCodeSnippet
    src="code/mod4/temporarios-2024.rs"
    allowExecute={true}
    allowEdit={true} />

O contrário também acontece: código que compilava em 2021 pode falhar em 2024,
porque o temporário agora morre mais cedo:

```text
error[E0716]: temporary value dropped while borrowed
  |
2 |     let x = { &String::from("1234") }.len();
  |                ^^^^^^^^^^^^^^^^^^^^   --- borrow later used by call
  |                |
  |                creates a temporary value which is freed while still in use
  |
  = note: consider using a `let` binding to create a longer lived value
```

A correção é tirar o temporário do bloco e dar um nome a ele:
`let s = { &String::from("1234") }; let x = s.len();`.

Em `if let`, os temporários do lado direito são destruídos antes de entrar no
`else`. Isso evita deadlocks com `RwLock`, mas pode quebrar código que contava
com o comportamento antigo. Se isso acontecer, a alternativa segura é reescrever
com `match`.

## Cheat sheet

**Ownership**

1. Cada valor tem um dono.
2. Um dono por vez.
3. Ao sair de escopo, o valor é destruído.

**Referências**

1. Vários `&` ou um `&mut`, nunca os dois.
2. A referência não pode viver mais que o dado.

**Elision**

1. Cada parâmetro de referência ganha um lifetime próprio.
2. Com um único parâmetro de referência, o retorno herda esse lifetime.
3. Em métodos, o retorno herda o lifetime de `self`.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Struct com referência sem lifetime | `E0106: missing lifetime specifier` | `struct Trecho<'a> { texto: &'a str }` |
| Usar `'a` em `impl` que não o declara | `E0261: use of undeclared lifetime name 'a` | `impl<'a> Trecho<'a>` |
| Retornar referência a valor local | `E0515: cannot return value referencing local variable` | devolver o valor com posse |
| Temporário morre cedo | `E0716: temporary value dropped while borrowed` | dar um nome ao valor com `let` |
| Usar struct depois do dado original | `E0597: ... does not live long enough` | manter o dado vivo por mais tempo |

## Resumo

- Structs com referência declaram `<'a>` e usam `&'a T` no campo.
- `impl<'a> Tipo<'a>` repete o lifetime para os métodos.
- Métodos que devolvem pedaço do campo usam `&'a`, não `&self`.
- `'static` é para dados que vivem o programa inteiro, não para calar o erro.
- A edition 2024 antecipa a destruição de temporários em blocos e em `if let`.

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="6-lifetimes-structs"
/>

Com as regras na mão, é hora de praticar no [laboratório](./7-laboratorio.md):
emprestar, fatiar e anotar lifetimes sobre o CRUD.
