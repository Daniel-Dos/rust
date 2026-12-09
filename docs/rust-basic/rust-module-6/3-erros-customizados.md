---
sidebar_position: 3
sidebar_label: Erros customizados
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import ErrorFlowDiagram from '@site/src/components/ErrorFlowDiagram';

# Erros customizados

Os erros da biblioteca padrão cobrem `io`, `parse` e pouco mais. O domínio da
sua aplicação tem falhas próprias: nome vazio, produto inexistente, estoque
insuficiente. Um enum de erro transforma essas falhas em um contrato que o
chamador consegue tratar.

## Objetivo

Ao final desta aula, você será capaz de:

- criar um enum de erro com variantes para cada falha de domínio;
- implementar `Display` para a mensagem ao usuário;
- implementar `std::error::Error` e encadear a causa com `source`;
- implementar `From` para usar `?` sem `map_err` manual;
- decidir quando um erro precisa de contexto próprio.

## Um enum de erro

Um erro de domínio é um enum: cada variante representa uma falha distinta, com
os dados necessários para explicá-la. O exemplo abaixo modela a criação de um
produto:

<InteractiveCodeSnippet
    src="code/mod6/erro-customizado.rs"
    allowExecute={true}
    allowEdit={true} />

Três peças aparecem juntas:

- `Display` define a mensagem legível, usada em `{}` e em logs;
- `std::error::Error` marca o tipo como erro e permite `source`;
- `From<ParseFloatError>` faz o `?` converter o erro do `parse` automaticamente.

`std::error::Error` exige `Debug + Display`. O `derive(Debug)` cuida do primeiro;
o `impl Display` cuida do segundo. Sem um dos dois, o compilador recusa o
`impl Error` com `E0277`.

## `source`: preservando a causa

Um erro de alto nível costuma envolver um erro de baixo nível. `source` devolve
a causa original, o que permite imprimir a cadeia inteira:

<InteractiveCodeSnippet
    src="code/mod6/erro-source.rs"
    allowExecute={true}
    allowEdit={true} />

`ErroConfig` não copia a mensagem do `ParseIntError`; ela guarda o erro original
em um campo e o devolve em `source`. O `anyhow` percorre essa cadeia com
`{erro:#}`; no ecossistema `tracing`, quem faz isso é o `tracing-error` com
`ErrorLayer`.

:::info[`source` é opcional]
A implementação padrão de `source` devolve `None`. Implemente apenas quando
existir uma causa real para encadear. Um erro de validação simples, como
`NomeVazio`, não tem causa anterior.
:::

## `From` e o operador `?`

Sem `From`, cada `?` exigiria um `map_err` para converter o erro. Com o `impl`,
o código fica linear:

```rust showLineNumbers
impl From<ParseFloatError> for ErroProduto {
    fn from(erro: ParseFloatError) -> Self {
        ErroProduto::PrecoInvalido(erro)
    }
}

fn criar(
    nome: &str,
    preco: &str,
) -> Result<(String, f64), ErroProduto> {
    if nome.trim().is_empty() {
        return Err(ErroProduto::NomeVazio);
    }

    let preco: f64 = preco.parse()?;
    Ok((nome.to_string(), preco))
}
```

Se o erro do `?` não tiver `From` para o erro do retorno, o compilador aponta
`E0277` e sugere implementar a conversão. Leia a sugestão: muitas vezes ela já
mostra o `impl` que falta.

<ErrorFlowDiagram
    variant="result-flow"
    caption="No caminho Ok o valor é transformado; no caminho Err o erro é convertido com From."
/>

## Erro de domínio ou erro de infraestrutura?

Nem toda falha merece uma variante no enum de domínio. Separe por camada:

| Camada | Exemplo | Tipo de erro |
| --- | --- | --- |
| Domínio | nome vazio, estoque insuficiente | enum tipado |
| Infraestrutura | banco fora, timeout, arquivo ausente | `io::Error`, erro do driver |
| Aplicação | falha ao cadastrar produto | contexto sobre o erro de domínio |
| Borda | requisição inválida | status HTTP + JSON |

O domínio não deve conhecer `sqlx`, `axum` nem `reqwest`. Ele declara as falhas
que fazem sentido para a regra de negócio; a camada de infraestrutura converte
os erros técnicos para o enum do domínio ou os envolve em um erro de aplicação.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Um enum de erro bem desenhado é documentação executável: o chamador vê
exatamente o que pode dar errado e escolhe o que tratar. Evite um único
`Erro(String)` genérico; ele obriga o chamador a comparar texto, o que quebra
com qualquer mudança de mensagem.

Se o número de variantes crescer demais, agrupe por área (`ErroPedido`,
`ErroEstoque`) ou use um erro opaco na API pública, tema da aula 6.

</div>
<div className="col col--5">

<LessonFigure
    name="erros"
    alt="Ferris organizando caixas de erro etiquetadas, representando variantes distintas de um enum de erro."
    caption="Cada variante é um caso que o chamador pode tratar."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer `Display` | `E0277: ... doesn't implement Display` | implemente `fmt::Display` |
| Esquecer `Debug` | `E0277: ... doesn't implement Debug` | derive `Debug` |
| `?` sem `From` | `E0277: the trait bound ... is not satisfied` | implemente `From` ou use `map_err` |
| Perder a causa original | nenhum erro, mas o log fica pobre | guarde o erro e implemente `source` |
| Usar `String` como erro | nenhum erro, mas o chamador não distingue casos | crie um enum de variantes |

## Resumo

- Um enum de erro modela as falhas do domínio com dados concretos.
- `Display` dá a mensagem; `Debug` e `Error` completam o contrato.
- `source` preserva a causa e permite imprimir a cadeia.
- `From` elimina `map_err` repetido e habilita o `?`.
- Domínio, infraestrutura e borda têm tipos de erro diferentes.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="3-erros-customizados"
/>

Escrever `Display`, `Error` e `From` à mão é repetitivo. Veja como
[`thiserror` e `anyhow`](./4-thiserror-anyhow.md) geram esse código para você.
