---
sidebar_position: 5
sidebar_label: Lifetimes e o borrow checker
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import MemoryDiagram from '@site/src/components/MemoryDiagram';

# Lifetimes e o borrow checker

Na aula 4, `primeira_palavra(&frase)` devolveu `&str` sem nenhuma anotação
estranha. Em outros casos, o compilador exige algo como `fn f<'a>(x: &'a str)
-> &'a str`. Esses `'a` são **lifetimes**: a forma de dizer ao borrow checker
qual é a relação entre a validade das referências.

## Objetivo

Ao final desta aula, você será capaz de:

- explicar o que é uma referência pendurada (*dangling*);
- entender o que o borrow checker compara quando valida um retorno;
- anotar lifetimes em funções;
- aplicar as três regras de elision;
- reconhecer quando a anotação é desnecessária.

## O problema: devolver uma referência a algo local

Este código não compila:

```rust showLineNumbers
fn main() {
    let r;
    {
        let x = String::from("x");
        r = &x;
    }
    println!("{r}");
}
```

O erro é `E0597`:

```text
error[E0597]: `x` does not live long enough
  |
4 |         let x = String::from("x");
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` é destruída no fim do bloco, mas `r` continua viva e aponta para ela. Se
isso fosse permitido, `r` seria uma referência pendurada. O compilador recusa
antes que o programa rode.

## O que o borrow checker compara

Cada referência tem um **lifetime**: o trecho do programa em que ela é válida.
O borrow checker compara o lifetime da referência com o lifetime do dado
apontado. A regra é simples: **o dado precisa viver mais que a referência**.

<MemoryDiagram
    variant="scope"
    caption="O escopo de x termina antes do uso de r; por isso o borrow checker rejeita o empréstimo."
/>

Essa comparação é feita em tempo de compilação e não vira código. O binário
gerado não carrega nenhuma checagem de lifetime.

## Anotando lifetimes em funções

Quando uma função recebe referências e devolve uma referência, o compilador
precisa saber de **qual** parâmetro o retorno vem:

<InteractiveCodeSnippet
    src="code/mod4/lifetime-longest.rs"
    allowExecute={true}
    allowEdit={true} />

Sem a anotação, a mensagem é `E0106`:

```text
error[E0106]: missing lifetime specifier
  |
6 | fn mais_longa(x: &str, y: &str) -> &str {
  |             ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the
          signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
6 | fn mais_longa<'a>(x: &'a str, y: &'a str) -> &'a str {
  |             ++++     ++          ++          ++
```

`<'a>` declara o parâmetro de lifetime; `&'a str` diz que aquelas referências
duram pelo menos `'a`. A anotação **não muda** a duração real das referências:
ela descreve a relação que o compilador deve verificar.

No caso de `mais_longa`, o contrato é: "para algum `'a`, recebo duas referências
que vivem pelo menos `'a` e devolvo uma referência válida por `'a`". Na prática,
o retorno herda o **menor** dos dois lifetimes.

## As três regras de elision

Escrever lifetimes em toda função seria ruído. O compilador aplica três regras
para inferir o que falta:

1. **Cada parâmetro de referência ganha um lifetime próprio.** `fn f(x: &str, y: &str)` vira `fn f<'a, 'b>(x: &'a str, y: &'b str)`.
2. **Se há exatamente um parâmetro de referência, o retorno herda esse lifetime.** `fn f(x: &str) -> &str` vira `fn f<'a>(x: &'a str) -> &'a str`.
3. **Se o parâmetro é `&self` ou `&mut self`, o retorno herda o lifetime de `self`.** É o que mantém os métodos legíveis.

Por isso `primeira(texto: &str) -> &str` compila sem anotação: a regra 2 resolve.
Já `mais_longa(x: &str, y: &str) -> &str` tem dois parâmetros, a regra 2 não se
aplica e o compilador não adivinha. Aí a anotação é obrigatória.

<InteractiveCodeSnippet
    src="code/mod4/lifetime-elision.rs"
    allowExecute={true}
    allowEdit={true} />

:::tip[Regra prática]
Se a função tem **um** parâmetro de referência ou é um método com `&self`, não
anote. Se tem **dois ou mais** parâmetros de referência e devolve referência,
anote.
:::

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Resumo

- Lifetime é o trecho em que uma referência é válida.
- O dado precisa viver mais que a referência que aponta para ele.
- `<'a>` e `&'a T` descrevem a relação, não a duração.
- Três regras de elision evitam anotação na maioria dos casos.
- `E0106` significa que o compilador não sabe de onde vem o retorno.
- `E0597` significa que o dado morre antes do último uso da referência.

</div>
<div className="col col--5">

<LessonFigure
    name="lifetimes"
    alt="Ferris observando linhas do tempo com escopos aninhados, representando a comparação de lifetimes feita pelo borrow checker."
    caption="O checker sobrepõe os escopos e confere quem vive mais."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Retorno sem origem definida | `E0106: missing lifetime specifier` | anotar `'a` nos parâmetros e no retorno |
| Uso após o dado morrer | `E0597: ... does not live long enough` | aumentar o escopo do dado |
| Retornar referência a valor local | `E0515: cannot return value referencing local variable` | devolver o valor com posse |
| Anotar quando não precisa | aviso `eliding a lifetime that's named elsewhere is confusing` | remover a anotação |

<LessonComplete
    moduleId="rust-basic-module-4"
    lessonId="5-lifetimes-funcoes"
/>

Falta o caso que mais aparece em código real: structs e métodos que
[guardam referências](./6-lifetimes-structs.md).
