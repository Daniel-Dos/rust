---
sidebar_position: 4
sidebar_label: Traits da biblioteca padrão
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Traits da biblioteca padrão

Você já usa `#[derive(Debug, Clone)]` desde os primeiros módulos. Por baixo,
`derive` gera implementações de traits da biblioteca padrão. Conhecer esses
traits muda a forma como você projeta tipos e entende mensagens do compilador.

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar `Debug` de `Display`;
- escolher entre `Clone`, `Copy` e empréstimo;
- usar `PartialEq` e `Default` com `derive`;
- implementar `From` e obter `Into` de graça;
- explicar a orphan rule e por que ela existe.

## Debug, Display e a formatação

`Debug` é a representação para desenvolvedores, usada com `{:?}` e `{:#?}`.
`Display` é a representação para o usuário final, usada com `{}`. `derive` gera
`Debug`, mas não `Display`: não há uma forma "óbvia" de mostrar um tipo, então a
implementação é manual.

<InteractiveCodeSnippet
    src="code/mod5/traits-std.rs"
    allowExecute={true}
    allowEdit={true} />

A saída mostra a diferença: `Display` imprime `Teclado (R$ 199.90)`; `Debug`
imprime a struct com os nomes dos campos. Se um tipo aparece em `{:?}`, ele
precisa de `Debug`; se aparece em `{}`, precisa de `Display`.

## Clone, Copy e PartialEq

`Clone` permite duplicar explicitamente com `.clone()`. `Copy` é uma cópia
implícita, bit a bit, e exige que o tipo não tenha destrutor. Tipos como `i32`,
`f64` e `bool` são `Copy`; `String` e `Vec<T>` não são, porque possuem um bloco
no heap para liberar.

`PartialEq` habilita `==` e `!=`. Derivar compara campo a campo. Para igualdade
total e reflexiva, existe `Eq`, que é um subtrait de `PartialEq` e pode ser
derivado quando todos os campos também são `Eq` (o que exclui `f64`).

`Default` fornece um valor inicial: `0`, `false`, `String::new()` e campos
derivados. É útil em construtores e em testes.

## From e Into

`From` define uma conversão. Ao implementar `From<Origem> for Destino`, você
ganha `Into<Destino>` para `Origem` automaticamente:

<InteractiveCodeSnippet
    src="code/mod5/from-into.rs"
    allowExecute={true}
    allowEdit={true} />

As três formas produzem um `Produto` por dois caminhos de conversão: `From<&str>`
e `From<(&str, f64)>`. Prefira implementar `From`, não `Into`: o `Into`
correspondente vem de graça. Essa conversão é a base do operador `?` no Módulo
06, que converte erros automaticamente.

## A orphan rule

Você pode implementar um trait para um tipo, mas há uma restrição: pelo menos um
dos dois precisa ser do seu crate. Não dá para implementar `Display` para
`Vec<i32>`, porque ambos vêm da biblioteca padrão:

```text
error[E0117]: only traits defined in the current crate can be implemented for
types defined outside of the crate
```

A regra existe para evitar conflitos: se dois crates implementassem o mesmo trait
para o mesmo tipo, o compilador não saberia qual usar. A solução é criar um tipo
local (um newtype) e implementar o trait para ele:

```rust showLineNumbers
struct MeuVec(Vec<i32>);

impl std::fmt::Display for MeuVec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
```

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

`derive` é conveniência, não mágica: ele gera o mesmo `impl` que você escreveria
à mão. Quando a implementação derivada não serve (por exemplo, `Display`), você
escreve o corpo.

Saber quais traits derivar também documenta a intenção do tipo: `Clone` diz que
duplicar é aceitável; a ausência de `Copy` sinaliza que há um recurso para
liberar.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de caixas organizadas, representando os traits da biblioteca padrão como ferramentas prontas."
    caption="A biblioteca padrão já traz o contrato; você só implementa."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `{}` sem `Display` | `E0277: ... doesn't implement Display` | derive `Debug` e use `{:?}`, ou implemente `Display` |
| Derivar `Copy` em tipo com heap | `E0204: the trait Copy cannot be implemented for this type` | use `Clone` |
| Implementar trait externo para tipo externo | `E0117: only traits defined in the current crate...` | crie um newtype local |
| Derivar `Eq` com `f64` | `E0277: the trait bound f64: Eq is not satisfied` | use só `PartialEq` |
| Esquecer `#[derive(Default)]` | `E0599: no function ... default` | derive `Default` ou implemente |

## Resumo

- `Debug` (`{:?}`) é para depuração; `Display` (`{}`) é para o usuário.
- `Clone` duplica explicitamente; `Copy` copia implicitamente e exige tipo sem
  destrutor.
- `PartialEq` habilita `==`; `Default` cria um valor padrão.
- Implemente `From` e ganhe `Into` de graça; isso alimenta o `?` no Módulo 06.
- A orphan rule exige que trait ou tipo seja do seu crate; newtype resolve.

<LessonComplete
    moduleId="rust-basic-module-5"
    lessonId="4-traits-std"
/>

Com os traits da biblioteca padrão no repertório, veja como trocar a
especialização por [trait objects e dispatch dinâmico](./5-trait-objects.md).
