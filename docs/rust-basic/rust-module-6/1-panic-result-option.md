---
sidebar_position: 1
sidebar_label: panic!, Result e Option
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# `panic!`, `Result` e `Option`

Em Java ou Go, uma falha inesperada vira exceção ou `error`; em Rust, o tipo do
retorno carrega a possibilidade de falha. Antes de propagar qualquer erro, você
precisa responder a uma pergunta: **esta falha é um bug do programa ou uma
situação esperada?**

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar `panic!`, `Result<T, E>` e `Option<T>`;
- usar `unwrap`, `expect` e `unwrap_or` com critério;
- reconhecer quando a ausência de valor não é um erro;
- explicar por que `Result` e `Option` obrigam o chamador a decidir.

## Duas categorias de falha

| Categoria | Exemplo | Ferramenta |
| --- | --- | --- |
| Bug ou invariante quebrada | índice fora do vetor, estado impossível | `panic!` |
| Falha esperada e recuperável | arquivo ausente, texto inválido, rede fora | `Result<T, E>` |
| Ausência prevista | produto não encontrado, campo opcional | `Option<T>` |

`panic!` interrompe a execução. Em binários, o padrão é desenrolar a pilha
(*unwind*) e rodar os destrutores; com `panic = "abort"` no `Cargo.toml`, o
processo aborta sem desenrolar. Nos dois casos, quem chamou não tem como se
recuperar daquele erro.

`Result` devolve o controle para o chamador. `Option` diz apenas que o valor
pode não existir, sem explicar o motivo. Escolher entre os dois é uma decisão de
modelagem, não de estilo.

## `Result<T, E>`

`Result` é um enum com duas variantes:

```rust showLineNumbers
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok` carrega o sucesso; `Err` carrega o motivo da falha. O exemplo abaixo usa
`parse`, que devolve `Result<u8, ParseIntError>`:

<InteractiveCodeSnippet
    src="code/mod6/result-basico.rs"
    allowExecute={true}
    allowEdit={true} />

Repare no `match`: o compilador não deixa você usar o valor sem tratar o erro.
`unwrap_or(0)` é a forma curta de dizer "se falhar, use zero". Já `unwrap()` e
`expect("mensagem")` entram em pânico no `Err`. Use-os quando a falha for
realmente impossível e o pânico for a resposta correta.

:::info[`Result` é `#[must_use]`]
Ignorar um `Result` gera aviso do compilador. A mensagem costuma dizer que o
valor precisa ser usado, porque descartar um erro silenciosamente é quase sempre
um bug.
:::

## `Option<T>`

`Option` representa ausência: `Some(valor)` ou `None`. Não é um erro; é a
resposta honesta para "pode não haver valor".

<InteractiveCodeSnippet
    src="code/mod6/option-vs-result.rs"
    allowExecute={true}
    allowEdit={true} />

A busca por `"Monitor"` devolve `None`, e isso é normal: o catálogo pode não ter
o produto. Já `parse_preco("abc")` devolve `Err`, porque o texto existe mas não é
um número válido. **Ausência não é falha; falha tem motivo.**

## Quando usar `panic!`

Use `panic!` quando continuar seria pior do que parar:

- um índice ou invariante que o programa garante e a violação é um bug;
- uma invariante de configuração quebrada, como porta fora da faixa 1 a 65535;
- um `match` que deveria ser impossível; nesse caso, prefira `unreachable!()`
  com uma mensagem que explique o porquê.

Não use `panic!` para entrada de usuário, arquivo ausente, resposta HTTP ruim ou
qualquer situação que o chamador possa tratar. Nesses casos, o retorno é
`Result`.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Um jeito prático de decidir: se a falha pode acontecer em produção sem indicar
um bug, ela deve virar `Result`. Se ela só acontece quando o programa está
errado, `panic!` é aceitável.

O `main` também pode devolver `Result`, o que permite usar `?` e imprimir o erro
com `Debug` antes de sair com código diferente de zero. Você verá isso na
próxima aula.

</div>
<div className="col col--5">

<LessonFigure
    name="erros"
    alt="Ferris diante de uma placa de erro, representando a escolha entre abortar e retornar um Result."
    caption="Falha esperada se retorna; bug se aborta."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `unwrap` em entrada externa | pânico em runtime, sem contexto | use `match`, `?` ou `unwrap_or` |
| Ignorar o `Err` de um `Result` | `unused Result that must be used` | trate ou propague com `?` |
| Confundir `None` com erro | nenhum erro, mas a API mente | use `Result` se houver motivo |
| Achar que `panic!` pode ser capturado pelo chamador | o processo encerra ou desenrola | retorne `Result` para falhas esperadas |
| Usar `expect` sem mensagem útil | `mensagem: <Debug do erro>` | escreva o que deveria ter acontecido |

## Resumo

- `panic!` é para bugs e invariantes quebradas; não é tratamento de erro.
- `Result<T, E>` representa sucesso ou falha com motivo.
- `Option<T>` representa ausência, que nem sempre é erro.
- `unwrap` e `expect` panicam; use quando a falha for impossível.
- `Result` é `#[must_use]`: ignorar o erro gera aviso.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="1-panic-result-option"
/>

Agora que você sabe representar a falha, veja como propagá-la sem encher o
código de `match`: [o operador `?`](./2-operador-interrogacao.md).
