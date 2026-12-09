---
sidebar_position: 5
sidebar_label: Consumo e coleta
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Consumo e coleta

Um iterador só faz trabalho quando alguém o consome. `collect`, `fold`, `sum` e
`partition` são consumidores: eles percorrem o pipeline e produzem um valor
final.

## Objetivo

Ao final desta aula, você será capaz de:

- coletar em `Vec`, `HashMap`, `String` e `Result`;
- usar turbofish quando o tipo não é óbvio;
- reduzir com `fold` e `reduce`;
- testar com `any`, `all` e `find`;
- separar em grupos com `partition`;
- escolher o consumidor certo para cada pergunta.

## `collect`

`collect` transforma um iterador em uma coleção. O tipo de destino vem da
anotação ou do contexto:

<InteractiveCodeSnippet
    src="code/mod7/collect.rs"
    allowExecute={true}
    allowEdit={true} />

Os quatro destinos mais comuns:

| Destino | Exemplo |
| --- | --- |
| `Vec<T>` | `iter.collect::<Vec<_>>()` |
| `HashMap<K, V>` | `iter.map(...).collect()` |
| `String` | `"texto".chars().collect()` |
| `Result<Vec<T>, E>` | `iter.map(parse).collect()` |

No último caso, o `collect` para no primeiro `Err`. É a forma idiomática de
validar uma lista inteira e devolver o primeiro erro.

## `fold` e `reduce`

`fold` carrega um acumulador explícito:

```rust showLineNumbers
let soma = numeros.iter().fold(0, |acc, n| acc + n);
```

`reduce` usa o primeiro item como acumulador inicial e devolve `Option`:

```rust showLineNumbers
let maior = numeros.iter().reduce(|a, b| if a > b { a } else { b });
```

Use `fold` quando existe um valor inicial natural (0 para soma, vazio para
lista). Use `reduce` quando o acumulador é o próprio item.

<InteractiveCodeSnippet
    src="code/mod7/fold-partition.rs"
    allowExecute={true}
    allowEdit={true} />

## Perguntas e respostas

| Pergunta | Consumidor |
| --- | --- |
| Qual é a soma? | `sum` |
| Qual é o maior? | `max_by_key` |
| Existe algum item que satisfaz? | `any` |
| Todos satisfazem? | `all` |
| Qual é o primeiro que satisfaz? | `find` |
| Em que posição está? | `position` |
| Quantos são? | `count` |
| Como separar em dois grupos? | `partition` |

`any` e `all` param no primeiro caso decisivo. `find` e `position` também param
cedo. Isso importa em coleções grandes e em iteradores infinitos.

:::info[Consumir duas vezes]
Depois de consumido, o iterador não volta. Se você precisa percorrer duas vezes,
crie outro com `iter()` ou colete os dados. Guardar o iterador não guarda os
itens.
:::

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A escolha entre `for` e pipeline é de legibilidade. Um pipeline de três
adaptadores é mais claro que três laços aninhados. Um `for` com `break`, `continue`
e lógica condicional complexa é mais claro que um `fold` gigante.

Não force pipeline em tudo. O objetivo é expressar a intenção, não usar o maior
número de métodos.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo diante de um funil, representando a coleta e a redução de dados."
    caption="O consumidor decide o formato final."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| `collect` sem tipo | `E0282: type annotations needed` | anote o destino ou use turbofish |
| Coletar `Result` e ignorar o erro | `unused Result` | trate com `?` ou `match` |
| Usar `sum` sem tipo | `E0282` | anote `let soma: i32 = ...` |
| `fold` com tipo de acumulador errado | `E0308` | ajuste o valor inicial |
| Consumir iterador duas vezes | `E0382` | recrie o iterador |

## Resumo

- `collect` escolhe o destino pelo contexto.
- `collect::<Result<Vec<_>, _>>()` para no primeiro erro.
- `fold` tem acumulador explícito; `reduce` usa o primeiro item.
- `any`, `all`, `find` e `position` param cedo.
- `partition` separa em dois grupos em uma passada.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="5-consumo-coleta"
/>

Falta o nível mais avançado: criar o seu próprio
[iterador customizado](./6-iteradores-customizados.md).
