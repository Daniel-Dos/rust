---
sidebar_position: 4
sidebar_label: O trait Iterator
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import IteratorPipelineDiagram from '@site/src/components/IteratorPipelineDiagram';

# O trait `Iterator`

O `for` do Módulo 02 esconde um trait: todo laço sobre uma coleção usa
`Iterator`. Entender esse trait muda a forma como você escreve laços: em vez de
comandar "para cada item, faça", você declara "transforme, filtre, colete".

## Objetivo

Ao final desta aula, você será capaz de:

- explicar `next`, `Item` e o contrato de `Iterator`;
- diferenciar `iter`, `iter_mut` e `into_iter`;
- reconhecer que adaptadores são lazy;
- compor `map`, `filter`, `filter_map`, `flat_map`, `take`, `skip`, `chain`,
  `zip` e `enumerate`;
- evitar `Vec` intermediário entre adaptadores.

## O contrato

`Iterator` tem um método obrigatório e um tipo associado:

```rust showLineNumbers
trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;
}
```

`next` devolve `Some(item)` enquanto houver item e `None` no fim. O `for` chama
`next` repetidamente até receber `None`. O `for` exige `IntoIterator`; todo
`Iterator` ganha essa implementação pronta, então um tipo com `next` também
funciona em `for` (aula 6).

## Três formas de iterar

| Chamada | Produz | Efeito |
| --- | --- | --- |
| `v.iter()` | `&T` | empresta cada item |
| `v.iter_mut()` | `&mut T` | empresta para alterar |
| `v.into_iter()` | `T` | consome o vetor |

`for v in &nums` equivale a `nums.iter()`. `for v in &mut nums` equivale a
`iter_mut()`. `for v in nums` consome o vetor e equivale a `into_iter()`.

## Laziness

Adaptadores como `map`, `filter` e `take` não percorrem nada. Eles constroem um
novo iterador que só trabalha quando alguém chama `next`, `collect`, `sum` ou
entra em um `for`:

<InteractiveCodeSnippet
    src="code/mod7/iterator-basico.rs"
    allowExecute={true}
    allowEdit={true} />

`numeros.iter().map(|n| n * 2)` não multiplica nada naquele instante. A
multiplicação acontece quando `next` é chamado. Por isso o compilador consegue
fundir as etapas e evitar vetores intermediários.

<IteratorPipelineDiagram
    caption="Adaptadores montam o pipeline; collect percorre e materializa o resultado."
/>

## Adaptadores comuns

<InteractiveCodeSnippet
    src="code/mod7/iterator-adapters.rs"
    allowExecute={true}
    allowEdit={true} />

| Adaptador | Efeito |
| --- | --- |
| `map(f)` | transforma cada item |
| `filter(f)` | mantém os itens em que `f` devolve `true` |
| `filter_map(f)` | transforma e descarta `None` |
| `flat_map(f)` | transforma cada item em um iterador e achata |
| `take(n)` | limita a `n` itens |
| `skip(n)` | descarta os primeiros `n` |
| `chain(outro)` | concatena dois iteradores |
| `zip(outro)` | pareia item a item |
| `enumerate()` | adiciona o índice |
| `peekable()` | permite espiar o próximo sem consumir |

`flat_map` é o que você usa quando cada item vira uma lista: uma frase vira
palavras, um pedido vira itens.

## `Iterator` e `IntoIterator`

`Iterator` é o protocolo de quem produz itens. `IntoIterator` é o protocolo de
quem pode virar iterador; é o que o `for` exige. `Vec<T>`, arrays, `HashMap` e
`&[T]` implementam `IntoIterator`.

```rust showLineNumbers
fn soma(itens: impl IntoIterator<Item = i32>) -> i32 {
    itens.into_iter().sum()
}
```

A função aceita `Vec`, array ou qualquer coisa que possa ser convertida em
iterador. A aula 6 mostra como implementar `IntoIterator` para um tipo próprio.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

O ganho dos adaptadores não é só estético. Um pipeline lazy percorre a coleção
uma vez e não aloca entre as etapas. Um `for` com `Vec` intermediário percorre
várias vezes e aloca em cada etapa.

O custo aparece quando você usa `collect` no meio do pipeline sem necessidade.
Se o próximo passo é outro adaptador, não colete: encadeie.

</div>
<div className="col col--5">

<LessonFigure
    name="corrida"
    alt="Ferris em uma pista com etapas marcadas, representando o pipeline de iteradores."
    caption="Um item por vez, etapa por etapa."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar o vetor depois de `into_iter` | `E0382: use of moved value` | use `iter()` ou clone consciente |
| Achar que `map` executa | nenhum erro, resultado vazio | consuma com `collect`/`for` |
| Tipo do item errado no `filter` | `E0308`/`E0277` | ajuste `&T` vs `T` |
| `collect` sem tipo | `E0282: type annotations needed` | anote ou use turbofish |
| Emprestar e mutar ao mesmo tempo | `E0502`/`E0499` | separe as fases |

## Resumo

- `Iterator` exige `next` e define `Item`.
- `iter`, `iter_mut` e `into_iter` diferem na posse.
- Adaptadores são lazy e só executam quando consumidos.
- `filter_map`, `flat_map`, `chain`, `zip` e `enumerate` compõem pipelines.
- `IntoIterator` é o que o `for` exige.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="4-iterator"
/>

Falta consumir o pipeline: veja [`collect`, `fold` e `partition`](./5-consumo-coleta.md).
