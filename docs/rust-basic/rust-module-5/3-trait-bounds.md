---
sidebar_position: 3
sidebar_label: Trait bounds e impl Trait
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Trait bounds e impl Trait

Generics dizem "serve para qualquer tipo"; bounds dizem "qualquer tipo que
cumpra este contrato". Sem bounds, você não consegue usar operadores nem chamar
métodos oferecidos por traits. Com bounds demais na assinatura, o código fica
ilegível. Rust oferece duas ferramentas para equilibrar isso: `where` e
`impl Trait`.

## Objetivo

Ao final desta aula, você será capaz de:

- exigir um ou vários traits com `T: A + B`;
- mover bounds para uma cláusula `where`;
- usar `impl Trait` em parâmetros e no retorno;
- explicar por que `impl Trait` no retorno esconde um único tipo concreto;
- reconhecer quando o compilador exige um bound (`E0277`).

## Vários bounds

Um parâmetro pode exigir mais de um comportamento:

<InteractiveCodeSnippet
    src="code/mod5/bounds.rs"
    allowExecute={true}
    allowEdit={true} />

`imprimir_tudo<T: Display>` exige formatação com `{}`. `descrever` exige dois
traits ao mesmo tempo e usa `where` para manter a assinatura legível:

```rust showLineNumbers
fn descrever<T>(item: &T) -> String
where
    T: Resumo + Display,
{
    format!("{item}: {}", item.resumo())
}
```

A forma curta `fn descrever<T: Resumo + Display>(...)` é equivalente. `where`
compensa quando há muitos parâmetros ou bounds longos; não é estilo obrigatório,
use o que deixar a leitura melhor.

## impl Trait em argumentos

`fn notificar(item: &impl Resumo)` é açúcar para um parâmetro genérico. O
chamador pode passar qualquer tipo que implemente `Resumo`, e a monomorphization
continua acontecendo. A diferença é que você não pode escolher o nome do tipo
nem usá-lo duas vezes na mesma assinatura.

```rust showLineNumbers
fn notificar(item: &impl Resumo) {
    println!("novo: {}", item.resumo());
}
```

Essa assinatura equivale a `fn notificar<T: Resumo>(item: &T)`. Use `impl Trait`
quando o tipo não precisa de nome; use o parâmetro nomeado `T` quando precisar
relacionar dois argumentos ou escrever um bound mais complexo.

## impl Trait no retorno

No retorno, `impl Trait` significa "devolvo um tipo concreto, mas o chamador só
precisa saber que ele implementa este trait". O tipo continua fixo: o mesmo em
todas as execuções e em todos os ramos.

<InteractiveCodeSnippet
    src="code/mod5/impl-trait-retorno.rs"
    allowExecute={true}
    allowEdit={true} />

O exemplo comentado mostra a restrição principal: `impl Trait` no retorno não é
um `dyn`. Você **não** pode devolver `Produto` em um ramo e `Curso` em outro,
porque isso seria um conjunto de tipos, não um tipo. Para escolher em runtime,
o caminho é `Box<dyn Trait>`, tema da aula 5.

:::info[Edition 2024: captura de lifetimes]
Na edition 2024, `impl Trait` no retorno captura **todos os lifetimes em escopo**,
mesmo os que o tipo concreto não usa. Em 2021, a captura era mais restrita. Se
precisar do comportamento antigo, use captura precisa com `use<>`:

```rust showLineNumbers
fn capture<'a>(_: &'a ()) -> impl Sized + use<> {
    ()
}
```

O `use<>` diz "este retorno não captura nenhum lifetime". Isso raramente aparece
no dia a dia, mas explica erros de lifetime que só surgem ao migrar para 2024.
:::

## Quando falta um bound

O erro `E0277` é o mais comum desta aula. Ele aparece quando você usa um método
ou operador que o tipo genérico não garante:

```text
error[E0277]: the trait bound `Produto: Resumo` is not satisfied
  --> src/main.rs:4:22
   |
 4 |     imprimir(&Produto);
   |     -------- ^^^^^^^^ unsatisfied trait bound
```

A correção é implementar o trait para o tipo ou relaxar a exigência da função.
O compilador costuma sugerir o bound exato, como fez com `PartialOrd` na aula 1.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Bounds não são burocracia: são a forma de o compilador saber o que pode fazer
com um `T` sem conhecer o tipo concreto. Quanto mais específico o bound, mais
métodos você pode chamar; quanto mais genérico, mais tipos aceitam a função.

O equilíbrio fica no menor bound que resolve o problema.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo, representando as garantias que os bounds dão ao código genérico."
    caption="O bound é a garantia de que o método existe."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Chamar método sem bound | `E0277: the trait bound ... is not satisfied` | adicione o trait ao bound |
| Tentar devolver dois tipos com `impl Trait` | `E0308: mismatched types` | use `Box<dyn Trait>` |
| Bound em posição errada | `E0404: expected trait, found type parameter` | lembre que bound é trait, não tipo |
| Usar `impl Trait` em variável ou campo | `E0562: impl Trait is not allowed in the type of variable bindings` | use um parâmetro genérico nomeado |
| Esperar que `impl Trait` seja dinâmico | nenhum erro, mas o modelo mental fica errado | `impl Trait` é um tipo concreto oculto |

## Resumo

- Bounds exigem comportamento: `T: A + B`.
- `where` é a forma longa, útil quando a assinatura cresce.
- `impl Trait` no argumento é açúcar para um parâmetro genérico.
- `impl Trait` no retorno esconde **um** tipo concreto, não vários.
- Na edition 2024, o retorno captura todos os lifetimes em escopo; `use<>` opta
  por não capturar.
- `E0277` indica bound faltando; leia a sugestão do compilador.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="3-trait-bounds"
/>

Na próxima aula você consolida os traits que já usa sem perceber:
[`Debug`, `Display`, `Clone`, `PartialEq` e `From`](./4-traits-std.md).
