---
sidebar_position: 5
sidebar_label: Variáveis, constantes e tipos
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Variáveis, constantes e tipos primitivos

**Objetivo:** declarar e alterar dados em Rust, escolher o tipo certo e entender
por que a linguagem começa imutável.

## Variáveis e mutabilidade

Em Rust, variáveis são **imutáveis por padrão**. Isso força você a ser explícito
quando um valor realmente precisa mudar.

<InteractiveCodeSnippet
    src="code/mod1/variaveis.rs"
    allowExecute={true}
    allowEdit={true} />

- `let nome = "Daniel";` cria uma variável imutável.
- `let mut idade = 30;` permite alterar o valor.
- A anotação de tipo é opcional quando o compilador consegue inferir.

:::danger[Reatribuir sem `mut`]
```rust showLineNumbers
let x = 10;
x = 11; // ERRO: cannot assign twice to immutable variable
```
:::

## Shadowing

Rust permite redeclarar uma variável com `let`. A nova variável **sombreia** a
anterior e pode inclusive ter outro tipo.

<InteractiveCodeSnippet
    src="code/mod1/sombreamento.rs"
    allowExecute={true}
    allowEdit={true} />

A diferença em relação a `mut`:

- `mut` altera o valor, mantendo o tipo.
- Shadowing cria uma nova variável, permitindo mudar o tipo.

## Constantes e estáticos

<InteractiveCodeSnippet
    src="code/mod1/constantes.rs"
    allowExecute={true}
    allowEdit={true} />

- `const NOME: Tipo = valor;`: avaliada em tempo de compilação e embutida no
  código onde é usada, sem endereço fixo.
- `static NOME: Tipo = valor;`: tem endereço fixo e vive por todo o programa.
- O tipo **é obrigatório** em constantes e estáticos.

`static mut` permite alterar o valor global, mas exige `unsafe`. Como o curso
evita `unsafe` por enquanto, prefira `const` sempre que possível.

:::tip[Convenção]
Constantes e estáticos usam `SCREAMING_SNAKE_CASE`, como `LIMITE_MAXIMO`.
:::

## Tipos primitivos

<InteractiveCodeSnippet
    src="code/mod1/tipos-primitivos.rs"
    allowExecute={true}
    allowEdit={true} />

### Inteiros

| Tipo | Faixa |
| --- | --- |
| `i8` / `u8` | -128 a 127 / 0 a 255 |
| `i16` / `u16` | -32.768 a 32.767 / 0 a 65.535 |
| `i32` / `u32` | ±2,1 bilhões / 0 a 4,2 bilhões |
| `i64` / `u64` | ±9,2 quintilhões / 0 a 18,4 quintilhões |
| `i128` / `u128` | cerca de ±1,7 × 10³⁸ / 0 a 3,4 × 10³⁸ |
| `isize` / `usize` | dependem da arquitetura (32/64 bits) |

O padrão para inteiros é `i32`. `usize` é usado em índices e tamanhos.

### Overflow

Em modo **debug**, um overflow provoca `panic`. Em modo **release**, o valor dá
a volta (*wrap*) por padrão, pois as verificações de overflow são desligadas para
ganhar desempenho. Quando você precisa de um comportamento explícito, use os
métodos da biblioteca padrão:

```rust showLineNumbers
fn main() {
    let maximo: u8 = 255;
    println!("{}", maximo.wrapping_add(1)); // 0
    println!("{:?}", maximo.checked_add(1)); // None
}
```

`wrapping_add` devolve o resultado depois da volta; `checked_add` devolve
`None` quando o valor não cabe no tipo. Use a versão que expressa a sua
intenção.

### Ponto flutuante

- `f32`: precisão simples.
- `f64`: precisão dupla (padrão).

### `bool` e `char`

- `bool`: `true` ou `false`.
- `char`: um caractere Unicode, delimitado por aspas simples (`'R'`), ocupa
  4 bytes.

### `&str` e `String`

- `&str`: empréstimo de texto, geralmente literais e slices.
- `String`: texto alocado no heap, que pode crescer e ser alterado.
  `String::from("Olá")` cria uma `String` a partir de um literal.

A diferença fica clara no módulo 04, quando estudarmos ownership. Por enquanto,
basta saber que literais como `"Olá"` são `&str`.

## Tuplas e arrays

<InteractiveCodeSnippet
    src="code/mod1/tuplas-arrays.rs"
    allowExecute={true}
    allowEdit={true} />

- **Tupla:** tamanho fixo, elementos de tipos diferentes, acesso por `.0`, `.1`.
- **Array:** tamanho fixo, elementos do mesmo tipo, acesso por índice.

Para coleções que crescem, usaremos `Vec` no Módulo 02.

## Operadores

<InteractiveCodeSnippet
    src="code/mod1/operadores.rs"
    allowExecute={true}
    allowEdit={true} />

Categorias principais:

- **Aritméticos:** `+`, `-`, `*`, `/`, `%`.
- **Comparação:** `==`, `!=`, `<`, `>`, `<=`, `>=` (retornam `bool`).
- **Lógicos:** `&&`, `||`, `!`.
- **Bitwise:** `&`, `|`, `^`, `<<`, `>>`.
- **Conversão:** `as` (explícita, com possível truncamento).

:::danger[Divisão inteira]
`10 / 3` resulta em `3`, não `3.33`. Para obter casas decimais, use `f64`:
`10.0 / 3.0`.
:::

## Formatação com `println!`

```rust showLineNumbers
fn main() {
    let preco = 19.9;
    let quantidade = 3;
    let total = preco * (quantidade as f64);

    println!("Total: R$ {total:.2}");              // R$ 59.70
    println!("Uma casa decimal: R$ {total:.1}");   // R$ 59.7
    println!("Debug: {:?}", (preco, quantidade));  // (19.9, 3)
}
```

- `{}`: exibição padrão.
- `{:?}`: formato de depuração (*debug*).
- `{:.2}`: duas casas decimais.
- `{nome}`: interpolação direta de variáveis.

Os parênteses em `(quantidade as f64)` deixam claro que a conversão acontece
antes da multiplicação. Sem eles o resultado seria o mesmo, porque `as` tem
precedência maior que `*`, mas o código fica mais fácil de ler.

## Resumo

- Variáveis são imutáveis por padrão; use `mut` quando necessário.
- Shadowing cria uma nova variável e pode mudar o tipo.
- `const` e `static` exigem tipo explícito.
- Conheça os inteiros, floats, `bool`, `char`, tuplas e arrays.
- Cuidado com divisão inteira e overflow.

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="5-variaveis-tipos"
/>

Hora de praticar no [laboratório](./6-laboratorio.md).
