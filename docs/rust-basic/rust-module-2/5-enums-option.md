---
sidebar_position: 5
sidebar_label: Enums e Option
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Enums e `Option`

Um pedido pode estar em análise, pago, enviado ou cancelado, **um** estado por
vez. Um desconto pode existir ou não. Uma busca pode encontrar ou não o item.

Structs descrevem "isto **e** aquilo". Enums descrevem "isto **ou** aquilo", e
`Option` é o enum que substitui o `null`.

## Objetivo

Ao final desta aula, você será capaz de:

- definir enums com variantes que carregam dados diferentes;
- implementar métodos em enums;
- usar `match` para tratar cada variante, inclusive com `Option`;
- usar `if let` e `unwrap_or` quando só um caso interessa;
- explicar por que Rust não tem `null`.

## Enums com dados

<InteractiveCodeSnippet
    src="code/mod2/enums-option.rs"
    allowExecute={true}
    allowEdit={true} />

Cada variante é uma forma possível do mesmo tipo `Comando`. Em outras
linguagens, você provavelmente usaria uma classe base com subclasses, ou um
inteiro com constantes e campos que só fazem sentido em alguns casos. O enum
junta tudo em um tipo fechado: **não existe** `Comando` que não seja uma dessas
quatro variantes.

### `impl` em enums

Enums também têm métodos, e o `match` dentro do método é o que abre cada
variante:

<InteractiveCodeSnippet
    src="code/mod2/enum-impl.rs"
    allowExecute={true}
    allowEdit={true} />

Em `Mover { .. }`, os `..` ignoram os campos; em `Escrever(_)`, o `_` ignora o
texto. Você só precisa nomear o que vai usar. O exemplo também usa
`match &comando` para acessar os dados internos sem mover o enum.

:::danger[`match` precisa cobrir todos os casos]
```rust showLineNumbers
enum Status {
    Ativo,
    Inativo,
}

fn main() {
    let status = Status::Ativo;

    match status {
        Status::Ativo => println!("ativo"),
    }
    // erro: non-exhaustive patterns: `Inativo` not covered
}
```
:::

Essa exigência é uma proteção: se alguém adicionar `Suspenso` ao enum amanhã, o
compilador aponta **todos** os `match` que precisam ser atualizados. Em
linguagens em que o `switch` não exige cobrir todos os casos, o novo valor
passaria sem aviso.

## `Option<T>`: o valor que pode faltar

Rust não tem `null`. O motivo é direto: em linguagens com `null`, o tipo
`String` pode ser um texto **ou** a ausência de texto, e nada no tipo avisa. O
programa descobre em tempo de execução, com uma exceção.

Em Rust, a ausência é explícita no tipo:

```rust showLineNumbers
// Definição simplificada do `Option` da biblioteca padrão.
enum Option<T> {
    Some(T), // existe um valor do tipo T
    None,    // não existe valor
}
```

`Option` já vem no prelúdio: você escreve `Option`, `Some` e `None` sem `use`.

```rust showLineNumbers
fn main() {
    let presente: Option<i32> = Some(42);
    let ausente: Option<i32> = None;

    println!("{presente:?} {ausente:?}"); // Some(42) None
}
```

O compilador **não deixa** você usar `Option<i32>` como `i32`. É preciso abrir a
caixa e tratar os dois casos. O exemplo abaixo reúne as três ferramentas:

<InteractiveCodeSnippet
    src="code/mod2/option.rs"
    allowExecute={true}
    allowEdit={true} />

- **`match`** deixa explícitos os dois caminhos: `Some` e `None`.
- **`if let`** serve quando só um caso interessa e o outro pode ser ignorado.
- **`unwrap_or`** devolve um valor padrão no lugar do `None`.

:::tip[Outras variações de `unwrap_or`]
`unwrap_or_default()` usa o valor padrão do tipo, e
`unwrap_or_else(|| ...)` calcula esse padrão só quando necessário.
:::

:::danger[`unwrap()` entra em pânico]
```rust showLineNumbers
fn main() {
    let numeros = vec![10, 20];
    let n = numeros.get(9).unwrap(); // pânico: called `Option::unwrap()` on a `None` value
    println!("{n}");
}
```
`unwrap()` diz "eu tenho certeza de que existe valor". Se essa certeza falhar, o
programa **aborta**. Use apenas quando a falha for impossível por construção ou
quando você quiser que o erro seja fatal. E prefira `expect("motivo")`, que
mostra uma mensagem sua.
:::

### Por que isso é melhor que `null`

- **O tipo conta a verdade.** `Option<Produto>` avisa que o produto pode não ser
  encontrado; `Produto` garante que ele existe.
- **O compilador obriga a tratar.** Não há como "esquecer" o caso vazio: o
  código não compila sem ele.
- **Não há exceção escondida.** O erro de ausência aparece onde você decide
  tratá-lo, não três camadas depois.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| `match` incompleto | `non-exhaustive patterns: None not covered` | adicionar o braço que falta ou `_` |
| Tratar `Option` como valor | `expected i32, found Option<i32>` | usar `match`, `if let` ou `unwrap_or` |
| Braços com tipos diferentes | `match arms have incompatible types` | devolver o mesmo tipo em todos |
| `unwrap()` em `None` | pânico `called Option::unwrap() on a None value` | tratar com `match`/`if let` |
| Usar o enum depois de um `match` que moveu dados | `use of moved value` | casar `match &valor` ou não usar depois |

## Resumo

- Enum representa **uma** entre várias formas, e cada variante pode ter dados
  próprios.
- Enums aceitam `impl`, igual a structs.
- `match` abre as variantes e exige cobrir todos os casos.
- `Option<T>` é `Some(T)` ou `None`; não existe `null` em Rust.
- `if let` simplifica um caso; `unwrap_or` oferece um padrão.
- `unwrap()` pode abortar o programa: use com critério.

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="5-enums-option"
/>

Com `if`, laços, `Vec`, `HashMap`, structs e enums no repertório, é hora de
juntar tudo no [laboratório](./6-laboratorio.md).
