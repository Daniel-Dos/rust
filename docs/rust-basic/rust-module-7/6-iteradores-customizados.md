---
sidebar_position: 6
sidebar_label: Iteradores customizados
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Iteradores customizados

Você já usou iteradores da biblioteca padrão. Agora vai criar os seus: um tipo
que guarda estado e implementa `next`, uma função que devolve `impl Iterator` e
um tipo que implementa `IntoIterator`.

## Objetivo

Ao final desta aula, você será capaz de:

- implementar `Iterator` para uma struct com estado;
- explicar por que `next` precisa de `&mut self`;
- devolver `impl Iterator` de uma função sem expor o tipo concreto;
- implementar `IntoIterator` para um tipo próprio;
- manter o estado sem materializar um `Vec` intermediário.

## Implementando `Iterator`

Um iterador é uma máquina de estado. O tipo guarda a posição atual e `next`
devolve o próximo item ou `None`:

<InteractiveCodeSnippet
    src="code/mod7/iterator-custom.rs"
    allowExecute={true}
    allowEdit={true} />

`Contador::new(5)` pode ser usado em `for`, `sum`, `map`, `collect` e qualquer
outro adaptador porque implementa `Iterator`. O `Item` é `u32`; o estado
(`atual`) avança a cada `next`.

`next` recebe `&mut self` porque altera o estado. Um iterador sem estado, como
um intervalo imutável, também pode implementar `Iterator`, mas ainda precisa da
assinatura exigida pelo trait.

## `impl Iterator` no retorno

Uma função pode devolver `impl Iterator<Item = ...>` sem revelar o tipo concreto.
Isso é útil quando o tipo é um encadeamento enorme de adaptadores:

<InteractiveCodeSnippet
    src="code/mod7/impl-iterator-retorno.rs"
    allowExecute={true}
    allowEdit={true} />

`pares_ate` devolve um `Filter<RangeInclusive<u32>, ...>`, mas o chamador só
precisa saber que é um iterador de `u32`. A assinatura fica legível e você pode
mudar a implementação sem quebrar o chamador.

O custo é que o tipo concreto é opaco: o chamador não pode nomeá-lo. Se precisar
de flexibilidade para devolver implementações diferentes, `Box<dyn Iterator>` é
a alternativa, com uma indireção por `next`.

## `IntoIterator`

`IntoIterator` é o que permite usar `for item in minha_estrutura`. Ele tem um
método `into_iter` e dois tipos associados:

```rust showLineNumbers
impl IntoIterator for Loja {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.produtos.into_iter()
    }
}
```

Ao implementar `IntoIterator` para `Loja`, `for produto in loja` consome a loja
e devolve cada `String`. Você também pode implementar para `&Loja` e `&mut Loja`,
permitindo iterar por empréstimo sem consumir.

:::info[`size_hint` e `ExactSizeIterator`]
`Iterator` tem um `size_hint` opcional que ajuda `collect` a reservar espaço.
`ExactSizeIterator` é um subtrait para iteradores com tamanho exato, como
`Vec::IntoIter`. Implementar `size_hint` é uma otimização, não uma obrigação.
:::

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Criar um iterador customizado vale a pena quando o estado é mais claro que um
`Vec` intermediário. Um gerador de sequência, um parser de tokens ou uma
paginação podem ser expressos como `next` sem materializar tudo.

Se a lógica cabe em `filter`/`map`, não crie um tipo novo. A complexidade extra
só se paga quando o estado é parte do contrato.

</div>
<div className="col col--5">

<LessonFigure
    name="rapido"
    alt="Ferris operando uma máquina com etapas, representando um iterador como máquina de estado."
    caption="Cada next avança o estado."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer `next` | `E0046: not all trait items implemented, missing: next` | implemente `next` |
| Tipo do `Item` errado | `E0277`/`E0308` | ajuste `type Item` e o retorno |
| `next` sem `&mut self` | `E0053` | use a assinatura do trait |
| Devolver iterador que empresta local | `E0515`/`E0597` | devolva dados com posse ou use lifetime |
| `impl Iterator` com dois tipos diferentes | `E0308` | use `Box<dyn Iterator>` ou enum |

## Resumo

- Implementar `Iterator` exige `Item` e `next(&mut self)`.
- O tipo guarda o estado; cada `next` avança.
- `impl Iterator` no retorno esconde o tipo concreto.
- `IntoIterator` habilita `for` em tipos próprios.
- `Box<dyn Iterator>` é a saída quando os tipos de retorno diferem.

<LessonComplete
    moduleId="rust-basic-module-7"
    lessonId="6-iteradores-customizados"
/>

Hora de praticar no [laboratório](./7-laboratorio.md): um pipeline de pedidos
com coleções, closures e iteradores.
