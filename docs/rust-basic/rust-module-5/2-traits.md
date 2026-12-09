---
sidebar_position: 2
sidebar_label: Traits
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Traits

Se `T` é só um nome, o compilador não sabe o que ele faz. Um **trait** declara o
que um tipo sabe fazer, e cada tipo decide como cumprir esse contrato. É a
resposta do Rust às interfaces de Java e C#, com uma diferença: implementar um
trait não cria hierarquia de classes nem herança de estado.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar um trait com métodos obrigatórios;
- implementar o trait para tipos concretos;
- fornecer métodos default que usam os métodos obrigatórios;
- entender `Self` dentro do trait e do `impl`.

## O contrato

Um trait lista assinaturas de métodos. Não há campos, construtor nem estado no
trait: só comportamento. Quem implementa assina o contrato e fornece o corpo.

<InteractiveCodeSnippet
    src="code/mod5/traits-resumo.rs"
    allowExecute={true}
    allowEdit={true} />

`Produto` e `Curso` não têm relação entre si, mas ambos implementam `Resumo`.
Uma função que aceita `impl Resumo` funciona para os dois, sem enum e sem herança.
Em Java, isso seria uma interface; a diferença é que o `impl` pode ser declarado
fora do tipo, desde que respeite a orphan rule (aula 4).

O `impl` é sempre `impl Trait for Tipo`. Se você inverter a ordem, o compilador
aponta erro de sintaxe. Dentro do `impl`, `self` é o valor do tipo concreto e
`Self` é o próprio tipo:

```rust showLineNumbers
trait Fabrica {
    fn criar(nome: &str) -> Self;
}

struct Produto {
    nome: String,
}

impl Fabrica for Produto {
    // Aqui Self é Produto, o tipo que está implementando o trait.
    fn criar(nome: &str) -> Self {
        Self {
            nome: nome.to_string(),
        }
    }
}
```

## Métodos default

Um trait pode trazer uma implementação pronta. O tipo só precisa implementar o
que não tem default:

<InteractiveCodeSnippet
    src="code/mod5/traits-default.rs"
    allowExecute={true}
    allowEdit={true} />

`Nota` só implementa `autor`. O método `resumo` vem do default e chama `self.autor()`,
que o compilador já sabe que existe. `Artigo` sobrescreve `resumo` para mudar a
mensagem. Isso é polimorfismo sem herança: o comportamento padrão mora no trait,
não em uma superclasse.

Há um limite: um método default não pode acessar campos, porque o trait não sabe
quais campos o tipo tem. Ele só pode chamar outros métodos do próprio trait.

:::info[Default não é obrigatório]
Você pode declarar um método com default e nunca sobrescrevê-lo. Isso é comum em
traits da biblioteca padrão, como `Iterator`, que tem dezenas de métodos
derivados de um único `next`.
:::

## Traits combinam com generics

O `T: PartialOrd` da aula anterior é um trait bound: `PartialOrd` é um trait da
biblioteca padrão. Na próxima aula você vai compor bounds, usar `where` e
`impl Trait` para deixar as assinaturas legíveis.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Um trait é um contrato verificável em tempo de compilação. O compilador confere
se cada `impl` cobre os métodos obrigatórios e se o tipo realmente oferece o
comportamento que a função exige.

Isso significa que não existe `ClassCastException` em tempo de execução para
chamar um método: se o código compilou, o método existe.

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro com um contrato escrito, representando o trait como acordo entre tipo e compilador."
    caption="O trait é o contrato; o impl é a assinatura."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer um método obrigatório | `E0046: not all trait items implemented, missing: ...` | implemente o método listado |
| Receiver ou tipo diferente do declarado | `E0053: method ... has an incompatible type for trait` | copie a assinatura exata, incluindo `&self` |
| Tentar acessar campo no método default | `E0609: no field ... on type ...` | o default só chama métodos do trait |
| Implementar trait de outro crate para tipo de outro crate | `E0117: only traits defined in the current crate...` | veja a orphan rule na aula 4 |

## Resumo

- Um trait declara comportamento; cada tipo fornece o corpo no `impl`.
- `impl Trait for Tipo` pode ficar fora da definição do tipo, respeitando a
  orphan rule.
- Métodos default usam os métodos obrigatórios do mesmo trait.
- `Self` é o tipo concreto dentro do `impl`.
- Traits são verificados em tempo de compilação: não há surpresa em runtime.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="2-traits"
/>

Agora que você sabe criar contratos, veja como exigir vários deles em uma
assinatura com [trait bounds e `impl Trait`](./3-trait-bounds.md).
