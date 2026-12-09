---
sidebar_position: 4
sidebar_label: if let, while let e let else
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# `if let`, `while let` e `let else`

Um `match` completo é ótimo quando todos os casos importam. Mas muitas vezes só
**um** caso interessa e o resto pode ser ignorado. Escrever todos os braços vira
ruído. Para esses casos, Rust oferece `if let`, `while let` e `let ... else`.

## Objetivo

Ao final desta aula, você será capaz de:

- usar `if let` como um `match` de um braço só;
- reconhecer o custo de abandonar a exaustividade;
- combinar `else if let` com `else if` comum;
- repetir enquanto um padrão casar com `while let`;
- usar `let ... else` com um `else` divergente;
- reconhecer `let chains` na edition 2024.

## `if let`: match de um braço só

`if let` testa um padrão e executa o bloco apenas se ele casar:

<InteractiveCodeSnippet
    src="code/mod3/if-let.rs"
    allowExecute={true}
    allowEdit={true} />

`if let Some(ambiente) = configuracao { ... }` é equivalente a um `match` com um
braço `Some` e um `None => {}` implícito. O bloco só roda quando o padrão casa.

### O custo de perder a exaustividade

Essa economia tem preço. Um `match` exaustivo avisa quando o enum ganha uma
variante nova; um `if let` **silenciosamente ignora** tudo o que não casa. Se
amanhã `Option` virasse um enum de três estados, o `if let Some` continuaria
compilando e deixaria o terceiro estado sem tratamento.

Use `if let` quando o outro caso realmente não importa. Se todos os casos
importam, use `match`. Esse é o critério, não o tamanho do código.

### `else` e `else if let`

`if let` aceita `else`, e o `else` pode conter outro `if let` ou um `else if`
comum:

```rust showLineNumbers
if codigo == 200 {
    // ...
} else if let 400..=499 = codigo {
    // ...
} else {
    // ...
}
```

A cadeia é testada de cima para baixo, igual a uma sequência de `if`. Não há
nada de especial em `else if let`: é só um `else` cujo bloco contém outro `if
let`.

## `while let`: repetir enquanto casar

`while let` repete o bloco enquanto o padrão continuar casando:

<InteractiveCodeSnippet
    src="code/mod3/while-let.rs"
    allowExecute={true}
    allowEdit={true} />

`Vec::pop()` devolve `Option<T>`: `Some(item)` enquanto há itens e `None` quando
o vetor esvazia. `while let Some(item) = fila.pop()` drena a fila de trás para
frente e para sozinho no `None`. Não há índice manual nem condição de tamanho,
então não há como esquecer de decrementar um contador.

O mesmo padrão serve para iteradores que devolvem `Option`, para remover itens
de uma estrutura e para consumir uma sequência até o fim.

## `let ... else`: caminho feliz em cima

`let ... else` tenta casar um padrão. Se casar, a variável fica disponível e o
código segue. Se não casar, o bloco `else` **precisa divergir**: `return`,
`break`, `continue` ou uma chamada que nunca retorna (`panic!`, `todo!`).

<InteractiveCodeSnippet
    src="code/mod3/let-else.rs"
    allowExecute={true}
    allowEdit={true} />

A vantagem é deixar o **caminho feliz** alinhado à esquerda, sem aninhar o resto
da função dentro de um `if let`. Compare:

```rust showLineNumbers
// Com if let: o caminho feliz fica indentado.
if let Some(x) = valor {
    // ... 10 linhas
} else {
    return;
}

// Com let ... else: o caso de erro sai cedo.
let Some(x) = valor else {
    return;
};
// ... 10 linhas no nível principal
```

`let ... else` só funciona quando o `else` diverge, porque a variável do lado
esquerdo precisa existir depois do `let`. Se o padrão falhar e o `else` apenas
continuar, a variável ficaria sem valor, e Rust não permite isso.

:::info[Opcional: let chains na edition 2024]
Desde o **Rust 1.88**, a edition 2024 permite encadear condições com `&&` dentro
de `if let` e `while let`:

```rust showLineNumbers
if let Some(x) = valor && x > 10 {
    println!("valor alto: {x}");
}
```

Antes disso, o mesmo efeito exigia aninhar dois `if let`. Este é só um vislumbre
de um recurso mais novo, que o Rust Book ainda não cobre. Você não precisa usar
`let chains` agora, e pode continuar com `if let` aninhado sem problema.
:::

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| `else` que não diverge | `else clause of let...else does not diverge` | usar `return`, `break` ou `continue` |
| `let ... else` sem `else` | `refutable pattern in local binding` (E0005) | adicionar `else { ... }` |
| Esquecer que `if let` não é exaustivo | nenhum aviso do compilador | usar `match` se todos os casos importam |
| `while let` em algo que nunca esvazia | laço infinito | garantir que a fonte mude a cada iteração |
| Usar `if let` para dois casos | código mais longo que o necessário | usar `match` |

## Resumo

- `if let` é um `match` de um braço, com `None => {}` implícito.
- `if let` não avisa sobre casos não tratados; use `match` quando todos importam.
- `else if let` combina com `else if` comum.
- `while let` repete enquanto o padrão casar, como em `while let Some(x) = pop()`.
- `let ... else` deixa o caminho feliz no nível principal.
- O `else` de `let ... else` precisa divergir.
- `let chains` com `&&` são estáveis na edition 2024 desde o Rust 1.88.

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="4-if-let-while-let"
/>

Com todas as ferramentas de padrões na mão, vamos usá-las para projetar tipos
melhores em [design idiomático com tipos](./5-design-tipos.md).
