---
sidebar_position: 1
sidebar_label: Vec e slices além do básico
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# `Vec` e slices além do básico

O Módulo 02 ensinou a criar `Vec`, inserir com `push`, acessar com `get` e
percorrer com `for`. Aqui você aprende as operações que aparecem quando o vetor
cresce, precisa ser ordenado, fatiado ou reorganizado sem copiar.

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar tamanho de capacidade e reservar espaço com `reserve`;
- dividir um vetor com `split_at` e percorrer `chunks` e `windows`;
- ordenar, remover duplicatas e buscar com `binary_search`;
- reconhecer operações que exigem closure e serão vistas na aula 3;
- evitar realocações e cópias desnecessárias.

## Recapitulação rápida

Se você fez o Módulo 02, isto já é conhecido:

| Operação | Onde foi vista |
| --- | --- |
| `Vec::new`, `vec![]` | aula 2 do Módulo 02 |
| `push`, `pop`, `len`, `is_empty` | aula 2 do Módulo 02 |
| `v[i]` e `v.get(i)` | aula 2 do Módulo 02 |
| `for` com `&` e `&mut` | aula 2 do Módulo 02 |

Não vamos repetir esses conceitos. O foco agora é o que vem depois.

## Capacidade não é tamanho

`len()` é quantos itens existem. `capacity()` é quanto espaço foi reservado no
heap. Quando o vetor passa da capacidade, ele realoca e copia os elementos:

<InteractiveCodeSnippet
    src="code/mod7/vec-capacidade.rs"
    allowExecute={true}
    allowEdit={true} />

Os valores exatos de capacidade dependem da implementação e não fazem parte do
contrato. O que importa:

- `len` nunca passa de `capacity`;
- `reserve(n)` garante espaço para mais `n` itens;
- `shrink_to_fit()` devolve o espaço não usado;
- se você sabe o tamanho final, `with_capacity` evita realocações.

Em um laço que insere milhares de itens, reservar antes faz diferença. Em um
vetor pequeno, a diferença é irrelevante.

## Fatiar sem copiar

`split_at` divide o vetor em duas referências. `chunks` agrupa em blocos;
`windows` desliza uma janela:

<InteractiveCodeSnippet
    src="code/mod7/vec-slices.rs"
    allowExecute={true}
    allowEdit={true} />

Nenhuma dessas operações copia os elementos: todas devolvem slices. Isso é
possível porque o vetor é contíguo na memória. `chunks(2)` produz `&[T]` de até
dois itens; `windows(2)` produz pares sobrepostos.

`binary_search` exige o vetor ordenado. Se encontrar, devolve `Ok(indice)`; se
não, devolve `Err(indice)` com a posição onde o item deveria entrar. Isso é
diferente de `contains`, que percorre linearmente.

## Ordenar e remover duplicatas

`sort()` ordena com `Ord`; `sort_by` e `sort_by_key` recebem closures (aula 3).
`dedup()` remove duplicatas **consecutivas**, então quase sempre vem depois de
`sort()`. Se a ordem original importa, `dedup` não serve.

Outras operações úteis:

| Operação | Efeito |
| --- | --- |
| `retain(f)` | mantém os itens para os quais a closure devolve `true` |
| `drain(..)` | remove um intervalo e devolve um iterador |
| `swap_remove(i)` | remove o item `i` em O(1), trocando-o com o último |
| `truncate(n)` | mantém apenas os primeiros `n` itens |
| `resize(n, valor)` | ajusta o tamanho, preenchendo com `valor` |

`swap_remove` não preserva a ordem, mas é mais rápido que `remove` para vetores
grandes.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A escolha entre `Vec` e outras coleções continua a mesma do Módulo 02: use `Vec`
quando a ordem importa, quando há repetição ou quando você percorre quase
sempre. Use mapa quando busca por chave é a operação dominante.

O que muda agora é o custo das operações. `insert(0, item)` desloca todos os
elementos; `push` no fim é amortizado O(1). Em um laço quente, essa diferença
aparece.

</div>
<div className="col col--5">

<LessonFigure
    name="rapido"
    alt="Ferris em uma pista, representando o custo das operações de vetor e a importância de evitar realocações."
    caption="Push no fim é barato; insert no começo desloca tudo."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Indexar fora do limite | pânico `index out of bounds` | use `get` para índice externo |
| Mutar enquanto itera | `E0499`/`E0502` | colete os índices ou separe os laços |
| Esquecer de ordenar antes de `binary_search` | resultado incorreto, sem erro | ordene antes |
| Usar `dedup` sem ordenar | duplicatas não consecutivas ficam | ordene antes ou use `HashSet` |
| Reservar capacidade sem necessidade | nenhum erro, mas memória à toa | reserve só quando souber o tamanho |

## Resumo

- `len` é uso; `capacity` é espaço reservado.
- `reserve` e `with_capacity` evitam realocações.
- `split_at`, `chunks` e `windows` devolvem slices sem copiar.
- `binary_search` exige vetor ordenado.
- `dedup` remove duplicatas consecutivas; ordene antes.
- `retain`, `sort_by` e `drain` aparecem com closures e iteradores na aula 3.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="1-vec-avancado"
/>

Na próxima aula você amplia o repertório de coleções com
[`HashSet`, `BTreeMap` e `BTreeSet`](./2-mapas-conjuntos.md).
