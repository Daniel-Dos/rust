---
sidebar_position: 6
sidebar_label: 'Arquitetura: generics, dyn e associated types'
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Arquitetura: generics, dyn e associated types

Você já viu as peças: generics, traits, bounds e trait objects. Falta a decisão
de arquitetura. Esta aula fecha o módulo com três recursos que aparecem em
qualquer biblioteca Rust madura: **associated types**, **supertraits** e
**implementações condicionais**. E termina com um guia para escolher entre
generics, `dyn`, enum e associated types.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar e usar associated types;
- entender por que `Item` não é um parâmetro genérico comum;
- combinar traits com supertraits;
- usar implementações condicionais para liberar métodos só quando o tipo
  satisfaz um bound;
- escolher entre generics, `dyn`, enum e associated types com critério.

## Associated types

Um associated type é uma "lacuna" que cada implementação preenche. Em vez de
`Colecao<T>`, o trait declara `type Item` e cada tipo define qual é o seu:

<InteractiveCodeSnippet
    src="code/mod5/associated-type.rs"
    allowExecute={true}
    allowEdit={true} />

A diferença para um parâmetro genérico é sutil e importante: com `type Item`, um
tipo implementa o trait **uma vez** e escolhe um único `Item`. Com
`Colecao<T>`, o mesmo tipo poderia implementar `Colecao<Produto>` e
`Colecao<String>`. Associated types expressam "existe um único tipo de item para
esta coleção"; parâmetros genéricos expressam "esta implementação serve para
vários tipos".

O `where C: Colecao<Item = Produto>` liga o tipo do item ao que a função espera.
Sem essa ligação, o compilador não sabe o que `colecao.primeiro()` devolve.

## Associated types e dyn

Quando você especifica o associated type, o trait continua utilizável como trait
object:

<InteractiveCodeSnippet
    src="code/mod5/dyn-associated.rs"
    allowExecute={true}
    allowEdit={true} />

`&dyn Colecao<Item = Produto>` é aceito porque `Item` foi fixado. Se o trait
tivesse um associated type em aberto, o compilador não conseguiria montar a
vtable, e você veria `E0191` (associated type não especificado).

## Supertraits

Um trait pode exigir outro como pré-requisito:

```rust showLineNumbers
trait Colecao {
    type Item;
    fn listar(&self) -> &[Self::Item];
}

trait ColecaoMutavel: Colecao {
    fn adicionar(&mut self, item: Self::Item);
}
```

`ColecaoMutavel: Colecao` significa que todo tipo que implementa
`ColecaoMutavel` também precisa implementar `Colecao`. Dentro de um método
default de `ColecaoMutavel`, você pode chamar `self.listar()` porque o supertrait
garante que o método existe.

Isso substitui a herança de interfaces de Java sem herdar estado. A relação é de
contrato, não de implementação.

## Implementações condicionais

Um `impl` pode valer só para os tipos que satisfazem um bound:

```rust showLineNumbers
struct Caixa<T> {
    valor: T,
}

impl<T> Caixa<T> {
    fn new(valor: T) -> Self {
        Self { valor }
    }
}

impl<T: std::fmt::Display> Caixa<T> {
    fn mostrar(&self) {
        println!("{}", self.valor);
    }
}
```

`new` existe para qualquer `T`; `mostrar` só existe quando `T: Display`. É assim
que a biblioteca padrão libera métodos extras em `Vec<T>` quando `T: Clone`, por
exemplo. O método não some do tipo: ele só está disponível sob a condição certa.

## Como escolher

| Necessidade | Ferramenta |
| --- | --- |
| Uma implementação para vários tipos, sem coleção mista | generics |
| Tipos diferentes na mesma coleção | `Box<dyn Trait>` |
| Conjunto fechado e conhecido de variantes | enum |
| Um único tipo de item por implementação | associated type |
| Relação "este trait exige aquele" | supertrait |
| Método só quando o tipo satisfaz um bound | impl condicional |

Uma heurística prática:

1. comece com um enum se as variantes são poucas e conhecidas;
2. use generics se o tipo concreto é escolhido pelo chamador;
3. use `dyn` se a coleção precisa misturar tipos ou se o tipo só é conhecido em
   runtime;
4. use associated types quando o trait descreve uma coleção ou um contêiner com
   um tipo de item bem definido.

Evite `dyn` por padrão: ele custa uma indireção e impede inlining. Evite generics
em excesso: cada instanciação aumenta o binário e o tempo de compilação.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A decisão não é ideológica. O compilador não liga para o nome que você escolhe,
mas o próximo leitor do código liga. Um `enum` deixa explícitas as variantes; um
`dyn` deixa explícito que novos tipos podem entrar sem recompilar o chamador;
generics deixam explícito que o tipo é escolhido na chamada.

Escolha o que comunica melhor a intenção.

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com um diagrama de decisão, representando a escolha entre generics, dyn e enums."
    caption="A melhor abstração é a que explica o problema."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar associated type que não existe | `E0220: associated type ... not found` | confira o nome no trait |
| `dyn` sem especificar associated type | `E0191: the value of the associated type ... must be specified` | escreva `dyn Trait<Item = ...>` |
| Esquecer o bound do supertrait | `E0277: the trait bound ... is not satisfied` | implemente o supertrait |
| Tentar dois `Item` para o mesmo tipo | `E0119: conflicting implementations` | use parâmetro genérico em vez de associated type |
| Chamar método de impl condicional sem o bound | `E0599: no method named ...` | garanta que `T` satisfaz o bound |

## Resumo

- Associated types fixam um tipo por implementação e são ideais para coleções.
- `dyn Trait<Item = X>` funciona quando o associated type é especificado.
- Supertraits exigem que o tipo cumpra outro contrato antes.
- Impl condicional libera métodos só quando o bound é satisfeito.
- Escolha entre enum, generics, `dyn` e associated types pelo problema, não pela
  novidade.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="6-arquitetura-traits"
/>

Agora é hora de praticar tudo isso no [laboratório](./7-laboratorio.md): um
repositório genérico com traits, dispatch estático e trait objects.
