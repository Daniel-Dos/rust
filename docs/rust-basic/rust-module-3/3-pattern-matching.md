---
sidebar_position: 3
sidebar_label: Pattern matching
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Pattern matching

No Módulo 02 você usou `match` como um `switch` mais rigoroso. Agora vamos ver
que padrões são uma linguagem própria: eles aparecem em `let`, em parâmetros, em
`for` e em `match`, e conseguem **desmontar** estruturas complexas em uma única
linha.

## Objetivo

Ao final desta aula, você será capaz de:

<LessonFigure
    name="match"
    alt="Ferris opera uma máquina de triagem com a placa match x; moedas caem em caixas rotuladas Star, Circle e Square(sq), e uma última caixa recolhe o que não casou."
    caption="Cada padrão descreve o formato que a caixa aceita; o `_` é a caixa de tudo o que sobra."
    size="small"
    align="right"
/>

- usar padrões em `let`, em parâmetros de função e em `for`;
- desmontar tuplas, structs e as três formas de variante de enum;
- combinar padrões com `|`, faixas `..=`, `_` e `..`;
- adicionar guards com `if` dentro do braço;
- guardar o valor testado com `@`;
- explicar por que guards afetam a checagem de exaustividade.

## Padrões em `let`, parâmetros e `for`

Um padrão é uma forma de descrever um valor e, ao mesmo tempo, dar nomes às suas
partes:

<InteractiveCodeSnippet
    src="code/mod3/patterns-estruturas.rs"
    allowExecute={true}
    allowEdit={true} />

O exemplo mostra os três lugares mais comuns:

- **`let (a, b, c) = (1, "dois", 3.0);`** desmonta uma tupla. Cada nome recebe o
  valor da posição correspondente.
- **`let Pessoa { nome, idade } = pessoa;`** desmonta uma struct. A sintaxe é a
  mesma do field init shorthand, mas agora do lado esquerdo do `=`.
- **`for (indice, valor) in [(0, "a"), (1, "b")]`** desmonta cada item do
  iterável.

Parâmetros de função também aceitam padrões: `fn soma_par((a, b): (i32, i32))`
recebe uma tupla e já entrega `a` e `b` separados.

### Structs, enums e padrões aninhados

No `match` sobre `Forma`, cada variante é desmontada de um jeito:

| Variante | Padrão | O que acontece |
| --- | --- | --- |
| `Circulo { raio }` | struct-like | pega o campo `raio` |
| `Retangulo { largura, altura }` | struct-like | pega dois campos |
| `Triangulo(base, altura)` | tuple-like | pega as posições |
| `Ponto` | unitária | não tem dado para extrair |

Padrões podem ser aninhados: dentro de uma variante você pode desmontar outra
struct ou tupla. O compilador acompanha a forma em cada nível.

### `_`, `_nome` e `..`

- **`_`** casa com qualquer valor e **não** guarda nada. Você não pode usá-lo no
  corpo.
- **`_nome`** também casa com qualquer valor, mas **guarda** o valor em `_nome`.
  O sublinhado inicial diz ao compilador que você talvez não use a variável, e
  evita o aviso de "não usada". Use quando precisa do valor mas ele não será
  lido agora.
- **`..`** ignora os campos ou posições restantes. `Pessoa { nome, .. }` pega só
  o nome e descarta idade e qualquer outro campo.

:::danger[`..` precisa ser inequívoco em tuplas]
```rust showLineNumbers
let numeros = (1, 2, 3, 4, 5);
match numeros {
    (.., segundo, ..) => println!("{segundo}"),
    // erro: `..` can only be used once per tuple pattern
}
```

Uma tupla aceita **apenas um** `..`, em qualquer posição. Com dois, o compilador
não sabe quantos elementos ficam de cada lado e acusa
`` `..` can only be used once per tuple pattern ``. Escreva
`(primeiro, .., ultimo)` ou `(.., segundo, terceiro)`.
:::

### `|` e faixas

`4 | 5` casa com `4` ou `5`. `6..=9` casa com qualquer valor de `6` a `9`,
inclusive. Os dois podem ser combinados com `_` para cobrir o resto.

## Guards

Um **guard** é uma condição extra no braço, escrita com `if` depois do padrão:

<InteractiveCodeSnippet
    src="code/mod3/patterns-guards.rs"
    allowExecute={true}
    allowEdit={true} />

`Some(x) if x % 2 == 0` só casa se o valor for `Some` **e** o número dentro dele
for par. Se o guard falhar, o `match` tenta o próximo braço, como se aquele
padrão não tivesse casado.

### A pegadinha do sombreamento que o guard resolve

Sem guard, um padrão como `Some(y)` cria uma variável **nova** chamada `y`, que
esconde a variável `y` de fora:

```rust showLineNumbers
let y = 10;
let valor = Some(5);

match valor {
    Some(y) => println!("casou com {y}"), // este `y` vale 5, não 10
    None => (),
}
```

Dentro do braço, `y` vale `5`; o `y` externo continua valendo `10`, mas fica
inacessível pelo nome. Para comparar com o valor de fora, troque o nome do
binding e use um guard:

```rust showLineNumbers
match valor {
    Some(n) if n == y => println!("igual ao y externo"),
    Some(n) => println!("outro valor: {n}"),
    None => (),
}
```

Agora `n` é o valor de dentro do `Some` e `y` é a variável externa: o guard
não cria bindings, então o `y` do guard é o de fora.

## Bindings com `@`

`@` permite testar um padrão e, ao mesmo tempo, guardar o valor inteiro em uma
variável:

<InteractiveCodeSnippet
    src="code/mod3/patterns-binding.rs"
    allowExecute={true}
    allowEdit={true} />

`id @ 3..=7` significa "case com a faixa e chame de `id` o valor que casou". Sem
`@`, você teria que escolher entre testar a faixa ou guardar o valor. `@` faz os
dois.

## Exaustividade e guards

Um `match` precisa cobrir **todos** os valores possíveis do tipo. É essa regra
que transforma o `match` em contrato: se um enum ganha uma variante, todo `match`
que não a trata deixa de compilar.

Guards, porém, **não contam** para a checagem de exaustividade. O compilador não
consegue provar que `x if x > 0` cobre todos os positivos, então trata aquele
braço como "pode não casar". Por isso o exemplo da temperatura termina com
`t =>`:

```rust showLineNumbers
let mensagem = match temperatura {
    t if t > 40 => "muito quente",
    t if t > 25 => "quente",
    t => "agradável ou frio", // sem este braço, o match não compila
};
```

A regra é: todo braço com guard é tratado como opcional, então o `match` ainda
precisa de braços sem guard que cubram todos os valores restantes (`_` ou um
binding como `t`).

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| `match` incompleto | `non-exhaustive patterns` | cobrir o caso que falta |
| Guard sem braço final | `non-exhaustive patterns` | adicionar `_` ou um binding |
| Dois `..` na mesma tupla | `` `..` can only be used once per tuple pattern `` | deixar só um `..` |
| Tentar ler `_` no corpo | o nome `_` não existe | usar `_nome` se precisar do valor |
| Variante com forma errada | `tuple variant ... written as struct variant` | conferir se é unit, tuple ou struct-like |
| Braços com tipos diferentes | `match arms have incompatible types` | devolver o mesmo tipo |

## Resumo

- Padrões aparecem em `let`, parâmetros, `for` e `match`.
- Structs e enums podem ser desmontados, inclusive de forma aninhada.
- `_` descarta, `_nome` guarda sem exigir uso, `..` ignora o resto.
- `|` combina alternativas e `..=` representa faixas.
- Guards adicionam condições e evitam sombreamento desnecessário.
- `@` testa e guarda o valor ao mesmo tempo.
- Guards não contam para a exaustividade, então o `match` ainda precisa de um
  catch-all.

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="3-pattern-matching"
/>

Quando só um caso interessa, escrever todos os braços é ruído. É aí que entram
[`if let`, `while let` e `let else`](./4-if-let-while-let.md).
