---
sidebar_position: 2
sidebar_label: Mapas e conjuntos além do HashMap
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Mapas e conjuntos além do `HashMap`

O Módulo 02 apresentou `HashMap`: `insert`, `get`, `remove`, iteração e `entry`
básico. Agora entram as coleções que resolvem os casos em que `HashMap` não é a
melhor escolha: conjuntos, mapas ordenados e operações de conjunto.

## Objetivo

Ao final desta aula, você será capaz de:

- usar `HashSet` para unicidade e operações de conjunto;
- usar `BTreeMap` e `BTreeSet` quando a ordem importa;
- escolher a coleção pela operação dominante;
- entender o custo de hashing e de comparação;
- reconhecer `entry` avançado e quando ele pede closure.

## Recapitulação rápida

Do Módulo 02, você já sabe:

| Operação | Onde foi vista |
| --- | --- |
| `HashMap::new`, `insert`, `get`, `remove` | aula 3 do Módulo 02 |
| `contains_key`, `len`, iteração com `for` | aula 3 do Módulo 02 |
| `entry(chave).or_insert(valor)` | aula 3 do Módulo 02 |
| chaves precisam de `Hash + Eq` | aula 3 do Módulo 02 |

O que segue é o que não cabia naquela introdução.

:::info[`derive` para chaves e comparações]
`#[derive(Hash, Eq, PartialEq)]` gera as implementações que `HashMap` e
`HashSet` exigem de uma chave: `Hash` calcula o código de hash e `Eq` compara
igualdade total. `PartialEq` vem junto porque `Eq` o exige. O `derive` foi
apresentado no Módulo 02 e aprofundado no Módulo 03; aqui ele aparece nos
laboratórios junto com `Debug`, `Clone` e `Copy`. `f64` não pode ser chave
porque não implementa `Eq` nem `Hash`.
:::

## `HashSet`: unicidade

`HashSet<T>` guarda valores únicos, sem valor associado. É a estrutura certa
para "quais tags existem", "quais ids já foram vistos" e operações de conjunto:

<InteractiveCodeSnippet
    src="code/mod7/hashset.rs"
    allowExecute={true}
    allowEdit={true} />

`insert` devolve `true` se o valor entrou e `false` se já existia. `union`,
`intersection` e `difference` devolvem iteradores; você pode percorrer com `for`
ou coletar depois (aula 5).

`HashSet` não garante ordem. Se a ordem importa, use `BTreeSet`.

## `BTreeMap`: chaves ordenadas

`BTreeMap<K, V>` mantém as chaves ordenadas por `Ord`. Isso custa mais que o
hash, mas permite ranges e acesso ao primeiro e ao último:

<InteractiveCodeSnippet
    src="code/mod7/btreemap.rs"
    allowExecute={true}
    allowEdit={true} />

`range("m"..="t")` percorre só o intervalo pedido, sem varrer o mapa inteiro.
`first_key_value` e `last_key_value` são O(log n).

## `BTreeSet`: valores únicos ordenados

`BTreeSet<T>` é o equivalente sem valor associado. Ele remove duplicatas e
mantém os valores em ordem, o que permite `first`, `last` e `range`:

<InteractiveCodeSnippet
    src="code/mod7/btreeset.rs"
    allowExecute={true}
    allowEdit={true} />

`intersection` e `union` devolvem iteradores ordenados. Use `BTreeSet` para
rankings, listas de permissões ordenadas e qualquer caso em que você precise
percorrer os valores em ordem sem abrir mão da unicidade.

## Como escolher

| Necessidade | Coleção |
| --- | --- |
| Ordem de chegada e repetição | `Vec` |
| Busca por chave, sem ordem | `HashMap` |
| Unicidade, sem ordem | `HashSet` |
| Chaves ordenadas e ranges | `BTreeMap` |
| Valores únicos ordenados | `BTreeSet` |
| Inserção e remoção nas pontas | `VecDeque` |
| Sempre o maior ou menor | `BinaryHeap` |

`HashMap` e `HashSet` são O(1) amortizado, mas dependem de uma boa função de
hash. `BTreeMap` e `BTreeSet` são O(log n) e não exigem `Hash`, só `Ord`.

:::info[`VecDeque` e `BinaryHeap`]
`VecDeque` é uma fila de duas pontas: `push_front` e `pop_front` são baratos.
`BinaryHeap` é uma fila de prioridade: `push` e `pop` devolvem sempre o maior
elemento. As duas ficam em `std::collections` e são amostra suficiente por
enquanto.
:::

## `entry` avançado

O `entry` básico você já viu. A versão completa permite decidir com o tipo
`Entry`:

```rust showLineNumbers
use std::collections::HashMap;

fn main() {
    let mut votos: HashMap<&str, u32> = HashMap::new();

    match votos.entry("rust") {
        std::collections::hash_map::Entry::Occupied(mut entrada) => {
            *entrada.get_mut() += 1;
        }
        std::collections::hash_map::Entry::Vacant(entrada) => {
            entrada.insert(1);
        }
    }

    println!("{votos:?}");
}
```

Na prática, `or_insert`, `or_insert_with` e `and_modify` cobrem quase tudo.
`or_insert_with` e `and_modify` recebem closures e aparecem na aula 3.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A escolha da coleção é uma decisão de complexidade, não de gosto. Se você busca
por id o tempo todo, `HashMap` ganha. Se precisa listar em ordem, `BTreeMap`
ganha. Se precisa das duas coisas, pode manter as duas estruturas ou aceitar o
custo de ordenar na saída.

Meça com dados realistas antes de trocar. Para coleções pequenas, a diferença
entre O(1) e O(log n) é irrelevante; para milhões de itens, ela decide.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris organizando caixas etiquetadas em prateleiras ordenadas, representando mapas e conjuntos."
    caption="Cada coleção organiza os dados de um jeito."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `mapa[chave]` com chave ausente | pânico | use `get` ou `entry` |
| Assumir ordem em `HashMap`/`HashSet` | nenhum erro, saída imprevisível | use `BTreeMap`/`BTreeSet` ou ordene |
| Chave sem `Hash + Eq` | `E0277: ... is not satisfied` | derive `Hash`, `Eq`, `PartialEq` |
| Usar `f64` como chave | `E0277` | `f64` não implementa `Eq`/`Hash`; use inteiro ou string |
| `dedup` em vez de `HashSet` | duplicatas não consecutivas ficam | use `HashSet` |

## Resumo

- `HashSet` garante unicidade sem ordem e suporta união, interseção e diferença.
- `BTreeMap` e `BTreeSet` mantêm ordem e permitem ranges.
- `HashMap` é O(1) amortizado; `BTreeMap` é O(log n).
- `entry` avançado usa `Occupied`/`Vacant`, mas `or_insert` resolve a maioria.
- `VecDeque` e `BinaryHeap` cobrem pontas e prioridade.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="2-mapas-conjuntos"
/>

Agora que as coleções estão no lugar, veja como passar comportamento para elas
com [closures](./3-closures.md).
