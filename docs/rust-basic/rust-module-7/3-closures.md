---
sidebar_position: 3
sidebar_label: Closures
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Closures

Uma closure é uma função anônima que captura o ambiente. Você viu closures em
`sort_by` nesta aula; `filter` e `map` são o combustível da próxima. Agora elas
deixam de ser sintaxe estranha e viram uma ferramenta de projeto.

## Objetivo

Ao final desta aula, você será capaz de:

- escrever closures com tipo inferido e usar `move`;
- diferenciar `Fn`, `FnMut` e `FnOnce`;
- explicar como a closure captura por referência, referência mutável ou posse;
- devolver uma closure com `impl Fn`;
- reconhecer os erros de empréstimo causados por captura.

## Sintaxe e inferência

```rust showLineNumbers
let dobro = |n: i32| n * 2;
let somar = |a, b| a + b;
```

O tipo dos parâmetros pode ser inferido pelo uso. Uma closure sem captura pode
ser passada para funções genéricas com `F: Fn(...)`:

<InteractiveCodeSnippet
    src="code/mod7/closures.rs"
    allowExecute={true}
    allowEdit={true} />

`aplicar<F: Fn(i32) -> i32>` aceita qualquer coisa que possa ser chamada como
função. `sort_by` recebe uma closure que compara dois elementos. `incrementa`
captura `contador` por referência mutável.

## Closures nas coleções

As APIs de coleção usam closures o tempo todo. Este exemplo mostra `sort_by_key`,
`retain`, `drain`, `and_modify` e `or_insert_with`:

<InteractiveCodeSnippet
    src="code/mod7/closures-colecoes.rs"
    allowExecute={true}
    allowEdit={true} />

`sort_by_key` ordena pela chave calculada. `retain` mantém os itens aprovados
pela closure. `drain(..)` esvazia o vetor devolvendo um iterador. No mapa,
`and_modify` altera só se a chave existir e `or_insert_with` só constrói o valor
padrão quando ela falta.

## `Fn`, `FnMut` e `FnOnce`

Os três traits descrevem como a closure usa o que capturou:

| Trait | Pode chamar | Captura típica |
| --- | --- | --- |
| `Fn` | várias vezes, sem alterar | por referência |
| `FnMut` | várias vezes, alterando | por referência mutável |
| `FnOnce` | uma vez, consumindo | por valor/posse |

Toda closure implementa pelo menos um deles. Uma closure que só lê captura por
`&T` e implementa `Fn`. Uma que altera captura por `&mut T` e implementa
`FnMut`. Uma que move o valor para fora implementa `FnOnce`.

```rust showLineNumbers
fn executar_uma_vez<F: FnOnce() -> String>(f: F) -> String {
    f()
}
```

## `move`

`move` força a closure a tomar posse do que captura. É necessário quando a
closure sobrevive ao escopo original, por exemplo ao ser devolvida por uma
função:

<InteractiveCodeSnippet
    src="code/mod7/closures-move.rs"
    allowExecute={true}
    allowEdit={true} />

`multiplicador` devolve `impl Fn(i32) -> i32`. O `move` leva `fator` para dentro
da closure, então o retorno não depende de uma variável local. Sem `move`, o
compilador recusaria com `E0515` ou `E0597`, porque a closure emprestaria algo
que morre no fim da função.

`FnMut` permite alterar o estado capturado. O empréstimo termina no último uso,
então `println!("{total}")` depois de `somar` funciona.

:::info[Captura por campo na edition 2021]
Desde a edition 2021, closures capturam campos individuais de uma struct, não a
struct inteira. Isso reduz conflitos de empréstimo. A edition 2024 mantém esse
comportamento; o Edition Guide cobre o caso em *disjoint closure captures*.
:::

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Closures são o combustível dos iteradores. `filter` e `map` recebem closures;
`fold` recebe uma closure que acumula; `sort_by` recebe uma closure que compara.
Entender `FnMut` evita boa parte dos erros de empréstimo da próxima aula.

Se a closure só existe para uma chamada e não captura nada, uma função comum
pode ser mais clara. Use closure quando precisar do ambiente.

</div>
<div className="col col--5">

<LessonFigure
    name="rapido"
    alt="Ferris passando uma caixa para outro Ferris, representando a captura e o move de uma closure."
    caption="A closure carrega o que capturou."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Mover valor capturado e usá-lo depois | `E0507: cannot move out of ...` | use `&`/`&mut` ou `clone` consciente |
| Alterar captura sem `mut` | `E0596: cannot borrow as mutable` | declare a closure como `mut` |
| Devolver closure que empresta local | `E0515`/`E0597` | use `move` |
| Chamar `FnOnce` duas vezes | `E0382: use of moved value` | use `Fn`/`FnMut` ou recrie |
| Esperar que closure e função tenham o mesmo tipo | `E0308` | closures têm tipo anônimo único |

## Resumo

- Closures capturam o ambiente e inferem tipos pelo uso.
- `Fn` lê, `FnMut` altera, `FnOnce` consome.
- `move` leva a posse para dentro da closure e permite devolvê-la.
- `impl Fn` no retorno esconde o tipo anônimo da closure.
- O empréstimo capturado termina no último uso da closure.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="3-closures"
/>

Com closures no repertório, você está pronto para o
[trait `Iterator`](./4-iterator.md) e seus adaptadores.
