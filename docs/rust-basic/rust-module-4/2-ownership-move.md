---
sidebar_position: 2
sidebar_label: Ownership e move
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import MemoryDiagram from '@site/src/components/MemoryDiagram';

# Ownership e move

Na aula anterior você viu onde os dados vivem. Agora vêm as regras que decidem
**quem é o responsável** por eles. Ownership é o que permite ao Rust liberar
memória sem coletor de lixo e sem `free` manual: existe sempre um dono, e o
compilador sabe quando ele sai de cena.

## Objetivo

Ao final desta aula, você será capaz de:

- aplicar as três regras de ownership;
- reconhecer quando um valor foi movido em vez de copiado;
- explicar por que `s1` deixa de ser válido depois de `let s2 = s1`;
- escolher entre `move`, `clone` e `Copy`;
- prever a ordem em que valores são destruídos.

## As três regras

1. Cada valor tem **um dono**.
2. Só pode haver **um dono por vez**.
3. Quando o dono sai de escopo, o valor é **destruído** (`drop`).

Essas regras valem para o programa inteiro, e o compilador as verifica sem
executar o código. Não há checagem em runtime nem custo em runtime.

## Move: passar a posse adiante

Atribuir um valor não `Copy` move a posse. Depois do move, a variável antiga
deixa de ser válida:

<InteractiveCodeSnippet
    src="code/mod4/move.rs"
    allowExecute={true}
    allowEdit={true} />

O compilador recusa o uso de `p1` depois do move com `E0382`:

```text
error[E0382]: borrow of moved value: `p1`
  |
2 |     let p1 = Produto { ... };
  |         -- move occurs because `p1` has type `Produto`,
  |            which does not implement the `Copy` trait
3 |     let p2 = p1;
  |              -- value moved here
4 |     println!("{p1:?}");
  |                ^^ value borrowed here after move
```

Repare nos três marcadores: onde o move acontece, por que o tipo não é `Copy` e
onde o valor foi usado depois. A mensagem quase sempre aponta a correção.

<MemoryDiagram
    variant="move"
    caption="Depois do move, só p2 aponta para o heap. O compilador invalida p1."
/>

O mesmo acontece ao passar o valor para uma função: `consumir(p2)` move `p2`
para dentro da função. Se quiser usar o valor depois, passe uma referência, tema
da próxima aula.

## `Copy`: tipos que não movem

Tipos simples, de tamanho fixo, implementam `Copy`. Neles, a atribuição copia o
valor e a variável antiga continua válida:

<InteractiveCodeSnippet
    src="code/mod4/clone-copy.rs"
    allowExecute={true}
    allowEdit={true} />

Implementam `Copy` os inteiros, `bool`, `char`, os floats e tuplas compostas só
por tipos `Copy`, como `(i32, i32)`. `String`, `Vec<T>` e structs com esses
campos **não** implementam `Copy`, porque copiar o conteúdo seria caro.

## `clone`: cópia explícita

Quando você realmente quer uma cópia independente, use `.clone()`. O custo fica
visível no código: quem lê sabe que houve alocação e cópia dos bytes.

Regra prática: **clone é a última opção, não a primeira**. Na maioria dos casos,
uma referência resolve. A aula 3 mostra como.

## `drop` e a ordem de destruição

Quando o dono sai de escopo, Rust chama `drop`. A ordem é a inversa da criação,
e blocos internos são destruídos antes:

<InteractiveCodeSnippet
    src="code/mod4/drop-ordem.rs"
    allowExecute={true}
    allowEdit={true} />

A saída mostra `fim do bloco interno`, depois `liberando b`, `fim do main`,
`liberando c` e por último `liberando a`. Essa ordem previsível é o que dispensa o GC: cada valor é
liberado exatamente uma vez, no ponto certo.

:::info[`mem::take` e `mem::replace`]
Quando você precisa esvaziar um valor sem perder o dono, como tirar um `Vec` de
dentro de uma struct, use `std::mem::take`. Ele devolve o valor antigo e deixa
um padrão no lugar. É um detalhe de código real, não obrigatório para entender
ownership.
:::

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar variável depois do move | `E0382: borrow of moved value` | usar referência ou reordenar |
| Mover dentro de laço | `E0382: use of moved value` na segunda iteração | mover uma vez ou iterar por referência |
| `clone` para calar o compilador | nenhum erro, mas cópia cara | repensar a API e usar `&` |
| Tentar `Copy` em tipo com `String` | `E0204: the trait Copy cannot be implemented for this type` | usar `Clone` |
| Derivar `Copy` e `Drop` juntos | `E0184: ... the type has a destructor` | escolher um dos dois |

## Resumo

- Cada valor tem um dono, um por vez, destruído ao sair de escopo.
- Atribuição e passagem para função movem valores que não são `Copy`.
- `Copy` copia de graça; `clone` copia o heap de forma explícita.
- `drop` roda na ordem inversa da criação.
- `clone` não é a primeira resposta: empréstimo geralmente basta.

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="2-ownership-move"
/>

Agora que o valor tem dono, veja como [emprestá-lo sem perdê-lo](./3-borrowing.md).
