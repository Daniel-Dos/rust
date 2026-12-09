---
sidebar_position: 5
sidebar_label: Trait objects
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import DispatchDiagram from '@site/src/components/DispatchDiagram';

# Trait objects

Generics resolvem "um código para vários tipos" em tempo de compilação. Mas
existe outro problema: guardar tipos **diferentes** na mesma coleção. Um
`Vec<T>` exige um único `T`; `Vec<Produto>` não aceita `Curso`. A solução é um
**trait object**: um valor que carrega os dados e um ponteiro para a tabela de
métodos do tipo concreto.

## Objetivo

Ao final desta aula, você será capaz de:

- criar referências `&dyn Trait` e valores `Box<dyn Trait>`;
- explicar o que é uma vtable e quando ela é consultada;
- montar coleções heterogêneas com `Box<dyn Trait>`;
- reconhecer os limites de dyn compatibility (antiga object safety).

## O que é um trait object

`dyn Trait` é um tipo sem tamanho conhecido em compilação: o compilador não sabe
qual é o tipo concreto por trás. Por isso ele sempre aparece atrás de um
ponteiro: `&dyn Trait` ou `Box<dyn Trait>`.

<InteractiveCodeSnippet
    src="code/mod5/dyn-box.rs"
    allowExecute={true}
    allowEdit={true} />

O vetor guarda dois elementos de tipos diferentes, `Produto` e `Curso`, porque
cada `Box<dyn Resumo>` contém dois ponteiros: um para os dados no heap e outro
para a vtable do tipo concreto. A chamada de `resumo()` consulta a vtable em
tempo de execução.

<DispatchDiagram
    variant="dyn"
    caption="O Box carrega o ponteiro dos dados e o ponteiro da vtable; a chamada é resolvida em runtime."
/>

## &dyn sem alocar

Se o valor já existe em algum lugar, você pode emprestá-lo como `&dyn Trait` e
evitar uma alocação:

<InteractiveCodeSnippet
    src="code/mod5/dyn-param.rs"
    allowExecute={true}
    allowEdit={true} />

`imprimir_todos` aceita um slice de referências a trait objects. `Produto` e
`Curso` continuam nas variáveis originais; o array guarda apenas os pares de
ponteiros. Use `&dyn` quando não precisa transferir posse; use `Box<dyn>` quando
o valor precisa viver dentro da coleção.

## dyn compatibility

Nem todo trait pode virar trait object. Para montar a vtable, o compilador
precisa conhecer o tamanho do retorno e não pode haver métodos genéricos, porque
cada instanciação teria uma entrada diferente.

```text
error[E0038]: the trait `Fabrica` is not dyn compatible
 --> src/main.rs:5:21
  |
5 |     let _f: Box<dyn Fabrica> = todo!();
  |                     ^^^^^^^ `Fabrica` is not dyn compatible
  |
2 |     fn criar<T>(&self) -> T;
  |        ^^^^^ ...because method `criar` has generic type parameters
```

As regras práticas de dyn compatibility:

- métodos não podem ter parâmetros de tipo genéricos;
- funções associadas sem `self` impedem o trait de ser `dyn` (não há entrada na
  vtable);
- constantes associadas também impedem o trait de ser `dyn`;
- métodos não podem devolver `Self` por valor;
- métodos com `&self` e retorno de tamanho fixo são permitidos;
- métodos que recebem `self` por valor não podem ser chamados em um `dyn`
  (`E0161`), porque o valor não tem tamanho conhecido.

A escotilha `where Self: Sized` retira o item da vtable e permite que o resto do
trait continue utilizável como `dyn`:

```rust showLineNumbers
trait Fabrica {
    fn criar(&self) -> String;

    // Não entra na vtable, então não impede o uso de dyn Fabrica.
    fn criar_padrao() -> Self
    where
        Self: Sized;
}
```

:::info[Object safety virou dyn compatibility]
Até recentemente o termo oficial era "object safety". O compilador atual fala em
**dyn compatible**. O conceito é o mesmo: o trait pode ser usado como `dyn Trait`.
:::

## Generics ou dyn?

| | Generics (`T: Trait`) | `dyn Trait` |
| --- | --- | --- |
| Resolução | compilação | execução (vtable) |
| Custo por chamada | zero | uma indireção |
| Tamanho do binário | cresce por tipo | uma versão |
| Tipos mistos na coleção | não | sim |
| Tipo concreto conhecido | sim | não |

A regra de bolso: comece com generics. Troque para `dyn` quando precisar de
coleções heterogêneas, de plugins carregados em runtime ou de reduzir o tamanho
do binário. Na próxima aula você vê a decisão com mais critérios, incluindo
associated types e supertraits.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Dispatch dinâmico não é "mais lento" de forma absoluta: é uma indireção a mais
por chamada, que muitas vezes o preditor de desvio esconde. O custo real aparece
quando a chamada está em um laço muito quente e impede inlining.

Meça antes de otimizar. Para a maioria dos códigos de aplicação, a flexibilidade
do `dyn` compensa.

</div>
<div className="col col--5">

<LessonFigure
    name="corrida"
    alt="Ferris decidindo entre dois caminhos em uma pista, representando a escolha entre dispatch estático e dinâmico."
    caption="Estático ou dinâmico: cada um resolve um problema diferente."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `dyn Trait` sem ponteiro | `E0277: the size for values of type dyn Trait cannot be known` | use `&dyn` ou `Box<dyn>` |
| Trait com método genérico como `dyn` | `E0038: ... is not dyn compatible` | mova o método genérico para outro trait |
| Método que devolve `Self` | `E0038: ... not dyn compatible` | devolva um tipo concreto ou use outro trait |
| Declarar `Vec<dyn Trait>` | `E0277: the size for values of type dyn Trait cannot be known` | use `Vec<Box<dyn Trait>>` |
| Esperar que `dyn` seja monomorfizado | nenhum erro, mas o modelo mental fica errado | `dyn` usa vtable em runtime |

## Resumo

- `dyn Trait` é um tipo sem tamanho conhecido e vive atrás de ponteiro.
- `Box<dyn Trait>` permite coleções heterogêneas.
- Cada trait object carrega dados e vtable; a chamada é resolvida em runtime.
- Trait objects só existem para traits dyn compatible.
- Generics especializam; `dyn` unifica. Escolha pelo problema, não por moda.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="5-trait-objects"
/>

Falta fechar a arquitetura: [associated types, supertraits e a decisão entre
generics e `dyn`](./6-arquitetura-traits.md).
